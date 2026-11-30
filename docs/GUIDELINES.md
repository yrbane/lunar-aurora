# Guidelines du projet

Conventions applicables au dépôt Lunar Aurora. Ce fichier s'étoffe progressivement ; chaque règle
doit rester vraie pour l'état actuel du dépôt (commande exacte, seuil chiffré si pertinent).

## Dépendances

- **Zéro dépendance, à l'exécution comme au build.** Le framework est livré en CSS/JS natif, sans
  bibliothèque tierce embarquée dans `dist/`. L'outil `aurora` (`tools/aurora/`) n'utilise que la
  bibliothèque standard de Rust : aucune crate, même en `dev-dependencies`.
  Vérification (aussi faite en CI) : `test "$(grep -c '^\[\[package\]\]' Cargo.lock)" = "1"`
- **Node n'est toléré que pour la documentation.** `package.json` n'a pas de `dependencies`, et
  ses `devDependencies` se limitent à `vitepress` et `vue`, jusqu'au remplacement de VitePress.

## Build

- **`dist/aurora.min.css` est généré, jamais édité à la main.** Commande :
  `cargo run --release -p aurora -- css src/aurora.css -o dist/aurora.min.css`. Le fichier est
  versionné ; `cargo test` échoue s'il n'est pas à jour ou s'il dépasse 231 186 octets.
- **Pas de transpilation ni de réécriture.** L'outil résout les `@import` et retire espaces et
  commentaires inutiles, rien d'autre : le CSS livré est celui qui est écrit dans `src/`.

## Sécurité

- **Audit de dépendances avant chaque publication de version.** Tant que VitePress est présent,
  lancer `npm audit` avant tout bump de version dans `package.json`. Corriger ce qui est sûr avec `npm audit fix` (jamais `--force`
  sans revue manuelle du changelog de la dépendance concernée). Toute vulnérabilité sans correctif
  sûr doit être consignée ci-dessous avec la date du contrôle et une date de réexamen — jamais
  silencieusement ignorée.

  **Dernier contrôle : 2026-11-30** (après `npm audit fix`) — `npm audit` rapporte 3 vulnérabilités
  (2 modérées, 1 haute) dans la chaîne `vitepress > vite > esbuild` (GHSA-67mh-4wv8-2f99, serveur de dev CORS). Impact
  limité à `npm run docs:dev` (serveur de développement de la documentation) ; `dist/aurora.min.css`
  et le CSS livré aux utilisateurs ne sont pas concernés. Aucun correctif disponible sans passer à
  `vitepress@2.0.0-alpha` (instable). Le problème disparaîtra avec le remplacement de VitePress
  par l'outil `aurora`.

## Architecture CSS

- **Discipline des cascade layers.** Tout nouveau module CSS doit être importé dans `src/aurora.css`
  via `@import url('./xxx.css') layer(<nom>)`, où `<nom>` fait partie de la liste déclarée en tête
  de fichier : `@layer reset, tokens, themes, typography, layout, components, icons, utilities,
  animations;`. Aucune règle ne doit être ajoutée hors layer (spécificité imprévisible). Ajouter un
  nouveau layer implique de l'insérer explicitement dans cette déclaration, à la position voulue
  dans la cascade.
