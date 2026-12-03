//! Serveur HTTP statique minimal, pour le développement local uniquement.
//!
//! Il n'écoute que sur la boucle locale, ne répond qu'à `GET` et `HEAD`, et
//! ne sert jamais un fichier situé hors de la racine.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Page servie, avec le code 404, aux adresses inconnues.
const NOT_FOUND_PAGE: &str = "/404.html";
const MAX_REQUEST_LINE: usize = 8192;
const MAX_HEAD: usize = 64 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(5);
const HEAD_END: &[u8] = b"\r\n\r\n";

pub struct Server {
    listener: TcpListener,
    addr: SocketAddr,
    /// Racine canonique.
    root: PathBuf,
}

/// Prépare un serveur pour `root` sur `127.0.0.1:port` ; le port 0 demande un port libre.
pub fn bind(root: &Path, port: u16) -> std::io::Result<Server> {
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotADirectory,
            "not a directory",
        ));
    }
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let addr = listener.local_addr()?;
    Ok(Server {
        listener,
        addr,
        root,
    })
}

impl Server {
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Sert les requêtes indéfiniment, un thread par connexion.
    pub fn run(self) -> std::io::Result<()> {
        let root = Arc::new(self.root);
        for stream in self.listener.incoming() {
            // Une connexion avortée ne doit pas arrêter le serveur.
            let Ok(stream) = stream else { continue };
            let root = Arc::clone(&root);
            std::thread::spawn(move || {
                // Le client a pu fermer la connexion : rien à signaler.
                let _ = handle(stream, &root);
            });
        }
        Ok(())
    }
}

/// Type MIME déduit de l'extension de `path`.
pub fn mime_type(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("gif") => "image/gif",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("wasm") => "application/wasm",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml",
        Some("webmanifest") => "application/manifest+json",
        _ => "application/octet-stream",
    }
}

/// Fichier à servir pour la cible de requête brute `request_target`, ou `None`
/// si elle ne désigne aucun fichier situé sous `root`.
pub fn resolve(root: &Path, request_target: &str) -> Option<PathBuf> {
    let root = root.canonicalize().ok()?;
    let end = request_target
        .find(['?', '#'])
        .unwrap_or(request_target.len());
    let decoded = percent_decode(request_target[..end].strip_prefix('/')?)?;
    if decoded.contains('\0') {
        return None;
    }
    let mut path = root.clone();
    for segment in decoded.split('/') {
        match segment {
            "" | "." => {}
            // Ni remontée (`..`), ni fichier caché (`.git`, `.env`).
            hidden if hidden.starts_with('.') => return None,
            _ => path.push(segment),
        }
    }
    if path.is_dir() {
        path.push("index.html");
    }
    // La forme canonique suit les liens symboliques : un lien qui sort de la
    // racine est refusé ici.
    let canonical = path.canonicalize().ok()?;
    (canonical.starts_with(&root) && canonical.is_file()).then_some(canonical)
}

/// Décode les séquences `%XX` ; `None` si l'une est invalide ou si le
/// résultat n'est pas de l'UTF-8.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

struct Response {
    status: u16,
    reason: &'static str,
    content_type: &'static str,
    body: Vec<u8>,
    /// Ajoute l'en-tête `Allow` (réponse 405).
    allow: bool,
}

impl Response {
    fn error(status: u16, reason: &'static str) -> Self {
        Response {
            status,
            reason,
            content_type: "text/plain; charset=utf-8",
            body: format!("{status} {reason}\n").into_bytes(),
            allow: status == 405,
        }
    }

    fn write_to(&self, stream: &mut TcpStream, with_body: bool) -> std::io::Result<()> {
        let allow = if self.allow {
            "Allow: GET, HEAD\r\n"
        } else {
            ""
        };
        let head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\
             Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
             Connection: close\r\n{allow}\r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len(),
        );
        stream.write_all(head.as_bytes())?;
        if with_body {
            stream.write_all(&self.body)?;
        }
        stream.flush()
    }
}

/// Lit les en-têtes de la requête, jusqu'à la ligne vide, la limite de taille
/// ou l'expiration du délai.
fn read_head(stream: &mut TcpStream) -> Vec<u8> {
    let mut head = Vec::new();
    let mut chunk = [0u8; 4096];
    while head.len() < MAX_HEAD && !head.windows(HEAD_END.len()).any(|w| w == HEAD_END) {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(read) => head.extend_from_slice(&chunk[..read]),
        }
    }
    head
}

/// Extrait la méthode et la cible de la ligne de requête.
fn parse_request_line(head: &[u8]) -> Option<(&str, &str)> {
    let end = head.windows(2).position(|w| w == b"\r\n")?;
    if end > MAX_REQUEST_LINE {
        return None;
    }
    let line = std::str::from_utf8(&head[..end]).ok()?;
    let mut parts = line.split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    let valid = !method.is_empty() && version.starts_with("HTTP/") && parts.next().is_none();
    valid.then_some((method, target))
}

/// Vrai si l'en-tête `Host` désigne la boucle locale. Un autre nom signale
/// une page tierce qui vise ce serveur par DNS rebinding.
fn has_loopback_host(head: &[u8]) -> bool {
    let head = String::from_utf8_lossy(head);
    let host = head.split("\r\n").skip(1).find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("host").then(|| value.trim())
    });
    let Some(host) = host else {
        return false;
    };
    let name = match host.strip_prefix('[') {
        Some(rest) => rest.split_once(']').map_or(host, |(address, _)| address),
        None => host.split(':').next().unwrap_or(host),
    };
    ["localhost", "127.0.0.1", "::1"]
        .iter()
        .any(|loopback| name.eq_ignore_ascii_case(loopback))
}

fn handle(mut stream: TcpStream, root: &Path) -> std::io::Result<()> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    let head = read_head(&mut stream);
    let Some((method, target)) = parse_request_line(&head) else {
        return Response::error(400, "Bad Request").write_to(&mut stream, true);
    };
    if !has_loopback_host(&head) {
        return Response::error(403, "Forbidden").write_to(&mut stream, true);
    }
    if method != "GET" && method != "HEAD" {
        return Response::error(405, "Method Not Allowed").write_to(&mut stream, true);
    }
    let file = |path: PathBuf, status, reason| {
        let body = std::fs::read(&path).ok()?;
        Some(Response {
            status,
            reason,
            content_type: mime_type(&path),
            body,
            allow: false,
        })
    };
    let response = resolve(root, target)
        .and_then(|path| file(path, 200, "OK"))
        // Comme un hébergeur statique : la page 404 du site, si elle existe.
        .or_else(|| resolve(root, NOT_FOUND_PAGE).and_then(|path| file(path, 404, "Not Found")))
        .unwrap_or_else(|| Response::error(404, "Not Found"));
    response.write_to(&mut stream, method == "GET")
}
