mod common;

use aurora::serve::{bind, mime_type, resolve};
use common::{fixture, run_cli};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};

/// Démarre un serveur sur un dossier de test ; un fichier `secret` se trouve
/// juste au-dessus de la racine servie.
fn start() -> (SocketAddr, PathBuf) {
    let dir = fixture(
        "serve",
        &[
            ("root/index.html", "<p>home</p>"),
            ("root/a.css", ".a{b:c}"),
            ("root/a b.css", ".space{}"),
            ("root/sub/index.html", "<p>sub</p>"),
            ("root/.env", "KEY=top secret"),
            ("root/sub/.git/config", "top secret"),
            ("secret", "top secret"),
        ],
    );
    let root = dir.join("root");
    let server = bind(&root, 0).unwrap();
    let addr = server.local_addr();
    std::thread::spawn(move || server.run());
    (addr, root)
}

/// Envoie une requête brute ; retourne (statut, en-têtes, corps).
fn send(addr: SocketAddr, raw: &[u8]) -> (u16, String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.write_all(raw).unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).unwrap();
    let split = response
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("réponse sans fin d'en-têtes");
    let head = String::from_utf8(response[..split].to_vec()).unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    (status, head, response[split + 4..].to_vec())
}

fn get(addr: SocketAddr, target: &str) -> (u16, String, Vec<u8>) {
    send(
        addr,
        format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes(),
    )
}

#[test]
fn serves_file_with_mime_and_security_headers() {
    let (addr, _) = start();
    let (status, head, body) = get(addr, "/a.css");
    assert_eq!(status, 200);
    assert_eq!(body, b".a{b:c}");
    for header in [
        "Content-Type: text/css; charset=utf-8",
        "Content-Length: 7",
        "Cache-Control: no-store",
        "X-Content-Type-Options: nosniff",
        "Connection: close",
    ] {
        assert!(head.contains(header), "{header} absent de :\n{head}");
    }
}

#[test]
fn directory_serves_index_html() {
    let (addr, _) = start();
    assert_eq!(get(addr, "/").2, b"<p>home</p>");
    assert_eq!(get(addr, "/sub/").2, b"<p>sub</p>");
}

#[test]
fn head_has_headers_but_no_body() {
    let (addr, _) = start();
    let (status, head, body) = send(addr, b"HEAD /a.css HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert_eq!(status, 200);
    assert!(head.contains("Content-Length: 7"));
    assert!(body.is_empty());
}

#[test]
fn missing_file_is_404() {
    let (addr, _) = start();
    assert_eq!(get(addr, "/nope.css").0, 404);
}

#[test]
fn query_string_is_ignored() {
    let (addr, _) = start();
    assert_eq!(get(addr, "/a.css?v=1#x").0, 200);
}

#[test]
fn percent_decoding_works() {
    let (addr, _) = start();
    assert_eq!(get(addr, "/a%20b.css").2, b".space{}");
}

#[test]
fn traversal_attempts_are_404() {
    let (addr, _) = start();
    for target in [
        "/../secret",
        "/%2e%2e/secret",
        "/sub/%2E%2E/%2E%2E/secret",
        "/a%00.css",
        "/%zz",
        "/%2",
        "secret",
    ] {
        let (status, _, body) = get(addr, target);
        assert_eq!(status, 404, "{target}");
        assert!(!body.windows(10).any(|w| w == b"top secret"), "{target}");
    }
}

#[cfg(unix)]
#[test]
fn symlink_escaping_root_is_404() {
    let (addr, root) = start();
    std::os::unix::fs::symlink(root.parent().unwrap().join("secret"), root.join("link")).unwrap();
    assert_eq!(get(addr, "/link").0, 404);
}

#[test]
fn other_methods_are_405() {
    let (addr, _) = start();
    let (status, head, _) = send(addr, b"POST / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert_eq!(status, 405);
    assert!(head.contains("Allow: GET, HEAD"));
}

#[test]
fn garbage_request_is_400() {
    let (addr, _) = start();
    assert_eq!(send(addr, b"\r\n\r\n").0, 400);
    assert_eq!(send(addr, b"GET\r\n\r\n").0, 400);
    let long = format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(9000));
    assert_eq!(send(addr, long.as_bytes()).0, 400);
}

#[test]
fn mime_types() {
    for (file, expected) in [
        ("a.html", "text/html; charset=utf-8"),
        ("a.css", "text/css; charset=utf-8"),
        ("a.js", "text/javascript; charset=utf-8"),
        ("a.mjs", "text/javascript; charset=utf-8"),
        ("a.SVG", "image/svg+xml"),
        ("a.woff2", "font/woff2"),
        ("a.wasm", "application/wasm"),
        ("a.webmanifest", "application/manifest+json"),
        ("a.unknown", "application/octet-stream"),
        ("noextension", "application/octet-stream"),
    ] {
        assert_eq!(mime_type(Path::new(file)), expected, "{file}");
    }
}

#[test]
fn resolve_returns_canonical_file_inside_root() {
    let (_, root) = start();
    let canonical_root = root.canonicalize().unwrap();
    assert_eq!(
        resolve(&root, "/sub/./index.html"),
        Some(canonical_root.join("sub/index.html"))
    );
    assert_eq!(
        resolve(&root, "/sub"),
        Some(canonical_root.join("sub/index.html"))
    );
    assert_eq!(resolve(&root, "/../secret"), None);
}

#[test]
fn serve_command_rejects_missing_dir_and_bad_port() {
    let (code, _, stderr) = run_cli(&["serve", "/nonexistent-aurora-dir"]);
    assert_eq!(code, 1);
    assert!(stderr.starts_with("error: "), "{stderr}");
    assert_eq!(run_cli(&["serve"]).0, 2);
    assert_eq!(run_cli(&["serve", ".", "--port", "abc"]).0, 2);
}

#[test]
fn dotfiles_are_never_served() {
    let (addr, root) = start();
    for target in ["/.env", "/sub/.git/config", "/%2eenv"] {
        let (status, _, body) = get(addr, target);
        assert_eq!(status, 404, "{target}");
        assert!(!body.windows(10).any(|w| w == b"top secret"), "{target}");
    }
    assert_eq!(resolve(&root, "/.env"), None);
}

#[test]
fn foreign_or_missing_host_is_403() {
    // Protection contre le DNS rebinding : seul un nom de boucle locale est accepté.
    let (addr, _) = start();
    for request in [
        "GET /a.css HTTP/1.1\r\nHost: evil.example\r\n\r\n",
        "GET /a.css HTTP/1.1\r\nHost: 127.0.0.1.evil.example:80\r\n\r\n",
        "GET /a.css HTTP/1.1\r\n\r\n",
    ] {
        assert_eq!(send(addr, request.as_bytes()).0, 403, "{request}");
    }
    for host in [
        "localhost",
        "LOCALHOST:3001",
        "127.0.0.1:3001",
        "[::1]:3001",
    ] {
        let request = format!("GET /a.css HTTP/1.1\r\nhost: {host}\r\n\r\n");
        assert_eq!(send(addr, request.as_bytes()).0, 200, "{host}");
    }
}

#[test]
fn missing_file_without_a_404_page_gets_a_plain_text_answer() {
    let (addr, _) = start();
    let (status, head, body) = get(addr, "/nope.html");
    assert_eq!(status, 404);
    assert!(
        head.contains("Content-Type: text/plain; charset=utf-8"),
        "{head}"
    );
    assert_eq!(body, b"404 Not Found\n");
}

/// Comme un hébergeur statique : la page `404.html` du site répond aux adresses
/// inconnues, avec le code 404.
#[test]
fn site_404_page_answers_unknown_addresses_with_status_404() {
    let dir = fixture(
        "serve",
        &[
            ("root/index.html", "<p>home</p>"),
            ("root/404.html", "<h1>perdu</h1>"),
        ],
    );
    let server = bind(&dir.join("root"), 0).unwrap();
    let addr = server.local_addr();
    std::thread::spawn(move || server.run());

    for target in ["/nope.html", "/a/b/c", "/.env"] {
        let (status, head, body) = get(addr, target);
        assert_eq!(status, 404, "{target}");
        assert!(
            head.contains("Content-Type: text/html; charset=utf-8"),
            "{head}"
        );
        assert_eq!(body, b"<h1>perdu</h1>", "{target}");
    }
    // Demandée par son adresse, c'est une page comme une autre.
    assert_eq!(get(addr, "/404.html").0, 200);
    assert_eq!(get(addr, "/").2, b"<p>home</p>");
    // HEAD : même code, sans corps.
    let (status, _, body) = send(addr, b"HEAD /nope HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert_eq!((status, body.is_empty()), (404, true));
}
