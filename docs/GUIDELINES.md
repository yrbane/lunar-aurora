# Guidelines du projet

Conventions applicables au dépôt Lunar Aurora. Ce fichier s'étoffe progressivement ; chaque règle
doit rester vraie pour l'état actuel du dépôt (commande exacte, seuil chiffré si pertinent).

## Dépendances

- **Zéro dépendance, à l'exécution comme au build.** Le framework est livré en CSS/JS natif, sans
  bibliothèque tierce embarquée dans `dist/`. L'outil `aurora` (`tools/aurora/`) n'utilise que la
  bibliothèque standard de Rust : aucune crate, même en `dev-dependencies`.
  Vérification (aussi faite en CI) : `test "$(grep -c '^\[\[package\]\]' Cargo.lock)" = "1"`
- **Aucun Node dans le dépôt.** `package.json` ne sert plus que de fiche d'identité (nom, version,
  licence) : ni `dependencies`, ni `devDependencies`, ni scripts. La documentation est construite
  par `aurora site docs -o site`.

## Build

- **`dist/aurora.min.css` est généré, jamais édité à la main.** Commande :
  `cargo run --release -p aurora -- css src/aurora.css -o dist/aurora.min.css`. Le fichier est
  versionné ; `cargo test` échoue s'il n'est pas à jour ou s'il dépasse 231 186 octets.
- **Pas de transpilation ni de réécriture.** L'outil résout les `@import` et retire espaces et
  commentaires inutiles, rien d'autre : le CSS livré est celui qui est écrit dans `src/`.

## Sécurité

- **Aucune dépendance à auditer.** Le dépôt n'a ni crate ni paquet npm ; le contrôle « zéro
  dépendance » de la CI en est le garde-fou. Toute dépendance ajoutée un jour devra arriver avec sa
  procédure d'audit.

## Architecture CSS

- **Discipline des cascade layers.** Tout nouveau module CSS doit être importé dans `src/aurora.css`
  via `@import url('./xxx.css') layer(<nom>)`, où `<nom>` fait partie de la liste déclarée en tête
  de fichier : `@layer reset, tokens, themes, typography, layout, components, icons, utilities,
  animations;`. Aucune règle ne doit être ajoutée hors layer (spécificité imprévisible). Ajouter un
  nouveau layer implique de l'insérer explicitement dans cette déclaration, à la position voulue
  dans la cascade.
