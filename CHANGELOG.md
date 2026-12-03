# Changelog

Toutes les modifications notables de Lunar Aurora sont documentées dans ce fichier.

Le format s'inspire de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet suit [SemVer](https://semver.org/lang/fr/).

> **Note de reconstitution** : ce fichier a été créé le 2026-08-22 à partir du journal Git, car aucun changelog n'existait au moment des publications 1.0.0 à 1.2.0. Les dates indiquées sont celles du commit qui a fait passer `package.json` à la version correspondante — elles ne reflètent pas nécessairement une date de publication distincte.

## 2.4.0 — 2026-12-03 · « HTML natif »

### Ajouté
- Composant **accordéon** (`src/components/accordion.css`) bâti sur `<details>` / `<summary>` : aucun JavaScript, panneaux exclusifs par l'attribut `name`, dépliage animé là où le navigateur le permet.
- Modale pilotée par le HTML : `commandfor` + `command="show-modal"` pour ouvrir, `<form method="dialog">` ou `command="close"` pour fermer, `closedby="any"` pour fermer au clic sur le fond.
- Test de bout en bout dans Chromium (`e2e_interactive`) : modale native, repli JavaScript, anciens attributs, accordéon exclusif.

### Modifié
- `src/js/modal.js` n'est plus qu'un repli pour les navigateurs sans `commandfor` ni `closedby` : un seul écouteur sur le document, plus de classe à instancier. Les attributs `data-open-modal` et `data-close-modal` restent pris en charge.
- Animation d'ouverture et de fermeture de la modale en CSS seul (`@starting-style`), blocage du défilement de la page par `:has()` : plus de classe `is-open` ni `la-modal-open`, plus de délai en JavaScript.
- `src/theme-switcher.js` est un module ES ; il se charge avec `<script type="module">`. `window.LunarThemes` reste disponible.
- `docs/components/interactive.md` réécrit.

### Corrigé
- La modale était transparente : `dialog.la-modal` annulait le fond de `.la-card`. Elle a maintenant sa propre surface (fond, bordure, ombre, largeur maximale).
- La comparaison par captures entre sources et bundle ne dépend plus des scripts de la page.
- `src/aurora.js` ne se chargeait pas : il importait un export par défaut que `theme-switcher.js` ne fournissait pas. Les onglets, les modales et les alertes refermables de la page d'exemple ne réagissaient donc pas.

### Supprimé
- `src/js/accordion.js` et le balisage `.la-accordion-trigger` / `aria-expanded` : remplacés par `<details>`.
- L'API `new Modal(element)`, `open()`, `close()` et `Modal.initAll()` : utilisez `dialog.showModal()` et `dialog.close()`.

## 2.3.0 — 2026-12-03 · « light-dark() »

### Modifié
- Les couleurs des modes clair et sombre sont écrites une seule fois avec `light-dark(clair, sombre)`, dans `tokens.css` et `themes/base.css`. Les deux copies du mode sombre (attribut `data-theme="dark"` et préférence du système) disparaissent ; le bundle perd 1,5 Ko.
- Le mode se choisit par `color-scheme` : celui du système par défaut, `data-theme="light"` ou `"dark"` pour le forcer. Les valeurs calculées des modes clair et sombre sont identiques à celles de la 2.2.0, vérifiées dans Chromium sur 42 variables.
- **Navigateurs** : `light-dark()` relève le plancher à Chrome/Edge 123, Firefox 120, Safari 17.5.
- Les préférences de contraste (`themes/preferences.css`) utilisent `light-dark()`.
- Thèmes de teinte (`ocean`, `forest`, `sunset`, `lavender`) : couleur primaire et dégradé écrits en `light-dark()`, rendu inchangé.

### Corrigé
- Sur un système en mode sombre, les couleurs sombres de base écrasaient celles des thèmes nommés : un thème clair (`8bits`, `mono`, `win95`…) s'affichait avec des fonds sombres, et un thème sombre (`cyberpunk`…) perdait ses propres surfaces. Chaque thème nommé déclare maintenant son mode (`color-scheme`) et rend de la même façon quel que soit le système.
- Un thème sombre nommé affiché sur un système clair reprend désormais les valeurs sombres pour les variables qu'il ne définit pas (code, ombres, bordures fines) au lieu des valeurs claires.
- `data-theme="light"` sur un bloc d'une page sombre repasse réellement ce bloc en clair ; auparavant il était sans effet.
- `data-theme="light"` et `"dark"` règlent aussi le rendu des éléments natifs (champs, barres de défilement).
- Contraste réduit (`prefers-contrast: less`) : les couleurs claires ne s'appliquent plus à une page forcée en sombre.

## 2.2.0 — 2026-12-03 · « À la carte »

### Ajouté
- Un fichier par thème dans `src/themes/` : `base.css` (clair, sombre, préférence du système), 17 familles de thèmes, `preferences.css` (contraste, mouvement réduit).
- Un fichier par composant dans `src/components/` : boutons, badges, formulaires, alertes, avatars, indicateur de chargement, séparateurs, squelettes, infobulle par attribut, sélecteur de thème et bascule clair / sombre rejoignent les composants déjà isolés.
- README : composer sa propre entrée avec les seules briques utilisées.
- Tests : chaque index importe tous les modules de son dossier et rien d'autre, chaque module se compile seul, une entrée à la carte pèse moins du quart du bundle complet.

### Modifié
- `src/themes.css` et `src/components.css` deviennent des index qui importent leurs modules ; `aurora.css` n'importe plus que ces index. L'ordre des règles est inchangé.
- `dist/aurora.min.css` perd 228 octets : les composants partagent un seul bloc `@layer components` au lieu de treize. Les règles sont identiques, dans le même ordre.
- `src/modal.css` devient `src/components/modal.css`.

### Supprimé
- `src/themes/_dark-vars.css`, qui n'était importé nulle part.

## 2.1.0 — 2026-12-03 · « Polices embarquées »

### Ajouté
- Police **Recursive** embarquée (`fonts/`, `src/fonts.css`) : un seul fichier variable pour les titres et le code, du sans au monospace par l'axe `MONO`. Nouveaux tokens `--la-font-display-settings` et `--la-font-mono-settings`.
- Module optionnel `src/emoji.css` : Noto Color Emoji en 11 tranches chargées à la demande. Sans lui, les émojis restent ceux du système. Nouveau token `--la-font-emoji`.
- Licences et provenance des polices dans `fonts/README.md` et `fonts/licenses/`.
- Tests : aucune `url()` distante dans les sources ni dans `dist/`, chaque police référencée existe dans le dépôt, les pages d'exemple ne chargent rien d'un tiers.

### Modifié
- **Material Symbols Outlined** est servie depuis `fonts/` et non plus depuis Google Fonts. Le fichier passe de 3,5 Mo à 325 Ko : seule la graisse 400 est fournie (les graisses 100 à 700 ne sont plus disponibles) ; `font-display` passe à `block` pour ne pas afficher le nom de l'icône pendant le chargement.
- Les titres `.la-h1` à `.la-h6` utilisent `--la-font-display` (Recursive).
- `--la-font-sans` ne nomme plus Inter, qui n'était pas fournie : le texte courant utilise la police du système.
- `--la-font-display` et `--la-font-mono` désignent Recursive au lieu de Special Gothic Expanded One et JetBrains Mono, qui n'étaient pas fournies.
- Pages d'exemple : plus aucun appel à Google Fonts, jsDelivr ni unpkg ; elles chargent `dist/` et `src/` par chemins relatifs.
- `dist/aurora.min.css` référence les polices par `../fonts/…` : le dossier `fonts/` doit être déployé à côté de `dist/`.

### Supprimé
- Les 24 photos Unsplash des thèmes (`--la-hero-image`) : elles déclenchaient une requête tierce. La variable reste lue par `blog.css`, avec le dégradé du thème en repli ; à vous de la définir avec une image que vous hébergez.

## 2.0.0 — 2026-11-30 · « Sans Node »

### Rupture
- `dist/aurora.min.css` n'est plus transpilé : le nesting CSS et les `@layer` sont livrés tels quels et doivent être pris en charge nativement par le navigateur (Chrome/Edge 112+, Firefox 117+, Safari 16.5+). Le fichier passe de 231 Ko à 144 Ko.
- Le build Vite + PostCSS est supprimé ; les scripts `npm run dev`, `build` et `preview` n'existent plus.

### Ajouté
- Outil `aurora` (`tools/aurora/`), écrit en Rust avec la seule bibliothèque standard, sans aucune crate.
- `aurora css` : résolution des `@import` (layers, `supports()`, requêtes média, imbrication, détection de cycles, erreurs positionnées `fichier:ligne:colonne`) et minification par jetons, sans réécriture des valeurs.
- `aurora serve` : serveur statique local pour ouvrir les exemples sans Vite. Il n'écoute que sur `127.0.0.1`, ne sert aucun fichier caché et rejette tout en-tête `Host` non local.
- Garde-fous de `aurora css` : fichier importé aux blocs non fermés refusé, `@import` distant placé après du contenu local refusé, sortie qui écraserait un fichier source refusée.
- Tests : propriétés vérifiées sur toutes les sources (jetons identiques avant et après minification, idempotence), `dist/` à jour et sous le budget de poids, comparaison par captures Chromium entre sources et bundle.
- Intégration continue GitHub Actions : format, clippy, tests, build, contrôle « zéro dépendance ».

### Modifié
- `examples/index.html` charge les sources par chemins relatifs.
- README : la commande `npm install lunar-aurora` et les liens unpkg, qui ne fonctionnaient pas (paquet non publié), sont remplacés par jsDelivr et l'auto-hébergement.
- `package-lock.json` régénéré après `npm audit fix`.

### Supprimé
- `vite.config.js`, `postcss.config.cjs` et les dépendances `vite`, `postcss`, `postcss-cli`, `postcss-import`, `postcss-preset-env`, `cssnano`, `autoprefixer`. Seul VitePress subsiste, pour la documentation.

## 1.2.2 — 2026-08-22 · « Premières conventions »

### Ajouté
- `docs/GUIDELINES.md` : premières règles de conventions du projet (dépendances runtime, audit de sécurité `npm audit`, architecture CSS en cascade layers), désormais référencé depuis le README.

## 1.2.1 — 2026-08-22 · « Mémoire du projet »

### Ajouté
- Changelog bilingue (`CHANGELOG.md` / `CHANGELOG.en.md`) reconstituant l'historique complet des versions précédentes.

## 1.2.0 — 2026-08-06

### Ajouté
- Dix nouveaux composants CSS : cartes, statistiques (tuiles de KPI avec tendance), écrans d'état vide, navigation (fil d'Ariane, pagination), retours utilisateurs (alertes/toasts éphémères, barres de progression, interrupteurs), surcouches (infobulles, menus déroulants sur `<details>`).

## 1.1.0 — 2026-08-06

### Ajouté
- Composant tableau de données (densités, zébrage, en-tête figé, colonnes triables).

## 1.0.0 — 2025-12-06

Première version publique du framework. Cette version a regroupé plusieurs mois de développement (décembre 2025 à avril 2026) sans changelog intermédiaire.

### Ajouté
- Cœur du framework : tokens de design en espace colorimétrique OKLCH, architecture CSS en cascade layers (`@layer reset, tokens, themes, typography, layout, components, icons, utilities, animations`), reset CSS, typographie fluide (`clamp()`).
- 30+ thèmes commutables via l'attribut `data-theme`, dont 10 thèmes rétro/geek (8-bits, Bubble Bobble, Galaxian, Mario, Windows 95, BSOD...), avec switcher de thème interactif et persistance `localStorage`.
- Système d'icônes SVG autonome, en remplacement de la dépendance à Google Fonts / Material Icons.
- Propriétés logiques CSS (`margin-inline-start`, `inset-inline-end`...) pour un support RTL natif.
- Composants JS headless accessibles : Tabs (navigation clavier ARIA), Accordéons, Modales (`<dialog>` natif), alertes/toasts fermables.
- Module d'utilitaires étendus (gap, transitions, hover, glassmorphism, composants « recette »).
- Système de build Vite + PostCSS (`postcss-preset-env`, `cssnano`) générant `dist/aurora.min.css`.
- Documentation VitePress dans `docs/`.
- Pages de démonstration dans `examples/` : landing, getting-started, composants, documentation.
- Boutons et badges avec variantes et tailles étendues.

### Corrigé
- Switcher de thème utilisant désormais les variables CSS de façon cohérente sur toutes les pages, au lieu de valeurs codées en dur.
- Mise à jour forcée du halo « mooncat » au changement de thème.
- Nommage des classes utilitaires `gap` harmonisé avec le préfixe `la-`.
- Variables du mode sombre inlinées dans `themes.css` (au lieu d'un import externe).
- Remplacement de `__dirname` (non disponible en ESM) dans la configuration Vite.

### Modifié
- Nommage des animations keyframes standardisé avec le préfixe `la-` (ex. `q-fade-in` → `la-fade-in`).
- Pages de démonstration refactorées pour consommer le framework Lunar Aurora plutôt que du CSS ad hoc.
