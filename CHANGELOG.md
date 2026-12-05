# Changelog

Toutes les modifications notables de Lunar Aurora sont documentées dans ce fichier.

Le format s'inspire de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet suit [SemVer](https://semver.org/lang/fr/).

> **Note de reconstitution** : ce fichier a été créé le 2026-08-22 à partir du journal Git, car aucun changelog n'existait au moment des publications 1.0.0 à 1.2.0. Les dates indiquées sont celles du commit qui a fait passer `package.json` à la version correspondante — elles ne reflètent pas nécessairement une date de publication distincte.

## 2.8.0 — 2026-12-05 · « Contrastes de tous les thèmes »

### Ajouté
- Couleurs de texte `--la-primary-text`, `--la-secondary-text`, `--la-accent-text`, `--la-success-text`, `--la-warning-text`, `--la-error-text` et `--la-info-text` : la teinte de la couleur d'origine, avec une clarté bornée pour rester lisible sur les surfaces. Une couleur déjà lisible n'est pas modifiée.
- Bornes `--la-ink-max` (0,45) et `--la-ink-min` (0,78), qu'un thème aux surfaces de clarté moyenne resserre.
- Fonds teintés `--la-secondary-subtle`, `--la-success-subtle`, `--la-warning-subtle` et `--la-error-subtle`, en clair comme en sombre.
- Le test `e2e_contrast` mesure désormais tous les thèmes, au repos et au survol, sous un système clair puis sombre : texte courant et atténué, liens, code, boutons, badges, étiquettes, pagination. Les thèmes sont lus dans la feuille de style ; le survol est simulé en réécrivant `:hover` en classe.

### Corrigé
- Le premier passage du test étendu relevait 2 142 contrastes sous 4,5 pour 1 ; il n'en reste aucun.
- Liens, code, boutons `outline`, `link` et `soft`, badges, étiquettes et classes `.la-text-primary` à `.la-text-error` emploient les couleurs de texte.
- Lien survolé dans `.la-prose` : il prenait la couleur primaire foncée, illisible en mode sombre (2,5 pour 1).
- Page courante de la pagination : le survol lui retirait son fond (1,1 pour 1).
- Badges et boutons `soft` en mode sombre : leur fond restait clair. Badges pleins `secondary`, `success`, `warning` et `error` : leur texte est blanc ou noir selon leur fond.
- Texte sur fond coloré : la luminance est maintenant celle de la couleur réellement affichée, ce qui corrige les couleurs hors du gamut sRGB (thème `cyberpunk` : 4,48 pour 1).
- `--la-text-muted` : 48 % de clarté en clair et 68 % en sombre au lieu de 55 % partout ; valeur corrigée dans les thèmes `bsod-light`, `eco-dark`, `geek-dark`, `hacker`, `mario`, `mono-dark`, `web90`, `win95` et `win95-dark`.
- Thème `lavender` : ses surfaces sont claires et fixes, mais il suivait le mode sombre du système, d'où un texte clair sur fond clair (1,1 pour 1). Il est maintenant toujours clair.
- Un thème posé sur un simple bloc (`<section data-theme="ocean">`) recalcule ses couleurs dérivées, `--la-text-on-primary` compris, au lieu de garder celles de la page.

### Modifié
- **Changements visibles** : le texte atténué est un peu plus contrasté ; les textes colorés trop pâles sont assombris en clair et éclaircis en sombre ; le badge `muted` emploie `--la-text-secondary` ; le survol d'un badge ou d'une étiquette rapproche son fond de la couleur de son texte au lieu d'appliquer une teinte primaire fixe.

## 2.7.0 — 2026-12-03 · « Contrastes »

### Corrigé
- Contraste de la couleur primaire en thème clair : sa clarté passe de 62 % à 55 %. Un lien ou du code en couleur primaire atteignait 4,1 pour 1 sur fond blanc ; il atteint maintenant 5,2 pour 1 (minimum AA : 4,5).
- Texte des boutons, du badge plein et de la page courante de la pagination : il était blanc quel que soit le fond, soit 3,2 pour 1 sur la couleur primaire en thème sombre, et moins de 3 pour 1 sur les boutons `secondary` et `success`.

### Modifié
- `--la-text-on-primary` n'est plus un blanc fixe : il vaut blanc ou noir selon la luminance de `--la-primary`, donc aussi pour une couleur primaire redéfinie par un thème.
- Le texte d'un bouton `.la-btn` plein est calculé de la même façon à partir de son fond réel, survol et variantes compris. **Changement visible** : en thème sombre le bouton primaire porte un texte noir, comme les boutons `secondary`, `success`, `accent` et `warning` dans les deux thèmes.

### Ajouté
- Test de bout en bout `e2e_contrast` : mesure dans Chromium le contraste des liens, du code, des boutons, du badge plein et de la pagination, en clair et en sombre.

## 2.6.0 — 2026-12-03 · « Adresse du site »

### Ajouté
- Variable `site_url` dans les gabarits : l'adresse du site donnée par `url` dans `site.conf`, toujours terminée par `/`. La variable `url` d'une page reste son chemin dans le site.

## 2.5.0 — 2026-12-03 · « Page 404 et JSON »

### Ajouté
- `aurora serve` répond aux adresses inconnues par la page `404.html` du dossier servi, avec le code 404, comme un hébergeur statique. Sans cette page, la réponse reste le texte `404 Not Found`.
- Filtre `json` dans les gabarits : `{{ nom | json }}` échappe une variable pour une chaîne JSON placée dans un `<script>` (données structurées JSON-LD) ; `<`, `>` et `&` y sont écrits en `\uXXXX`. Un filtre inconnu est une erreur.

## 2.4.0 — 2026-12-03 · « Configuration du site »

### Ajouté
- `aurora site` lit `<src>/site.conf` : chaque ligne `clé: valeur` devient une variable commune à toutes les pages, que l'en-tête d'une page peut redéfinir. Un nouveau site se décrit dans un seul fichier.
- Avec `url: https://exemple.org` dans `site.conf`, chaque page reçoit la variable `canonical` et un `sitemap.xml` est écrit. `sitemap: false` dans l'en-tête d'une page l'en exclut ; un `pages/sitemap.xml` écrit à la main garde la priorité.
- `template: true` dans l'en-tête d'une page Markdown : ses `{{ variables }}` sont remplacées avant la conversion. Sans cette clé, le corps d'une page Markdown reste recopié tel quel.
- Le dossier `pages/.well-known/` est copié (pour `security.txt`), alors que les autres fichiers cachés restent ignorés.

## 2.3.0 — 2026-12-03 · « Contrôle »

### Ajouté
- Commande `aurora check <dir>` : contrôle des pages d'un site construit, toujours sans aucune crate. Chaque défaut est donné sous la forme `fichier:ligne: message`, et la commande sort en erreur s'il y en a un.
- Liens et ressources : chaque `href` et `src` local mène à un fichier existant (chemins relatifs, absolus depuis la racine du site, dossiers avec `index.html`), chaque ancre `#id` à un élément de la page visée.
- Aucun tiers : script, feuille de style, image ou cadre chargé depuis un autre site. Les liens sortants ordinaires restent permis.
- Bases de chaque page : `<html lang>`, `<meta charset>`, `<meta name="viewport">`, `<title>` non vide ; attribut `alt` sur chaque image ; pas d'`id` en double.
- Tests : la documentation construite et les pages d'exemple du dépôt passent le contrôle.

### Corrigé
- Pages d'exemple : le lien « Features » de `docs.html` et `getting-started.html` visait une ancre absente de `index.html` ; il mène à `landing.html#features`. Les liens de démonstration de `components.html` visaient une ancre `#composants` qui n'existait pas.

## 2.2.0 — 2026-12-03 · « Générateur de site »

### Ajouté
- Commande `aurora site <src> -o <out>` : générateur de site statique, toujours sans aucune crate. Pages Markdown et HTML dans `pages/`, gabarits dans `layouts/`, fragments dans `partials/`, tout autre fichier copié tel quel.
- Gabarits : `{{ nom }}` (variable échappée), `{{ content }}`, `{{> fragment }}`, `\{{` littéral ; variables `title`, `content`, `url` et `root` (préfixe relatif vers la racine du site).
- En-tête de page `clé: valeur` entre deux lignes `---` : `title`, `layout` (`none` pour s'en passer) et variables libres.
- Les liens d'une page Markdown vers d'autres pages `.md` pointent sur leur version `.html`.
- Erreurs positionnées `fichier:ligne` : variable inconnue, gabarit ou fragment absent, fragment qui s'inclut lui-même, `{{` non fermé, en-tête mal formé, deux sources pour une même page, dossier de sortie placé dans les sources.
- La documentation du dépôt a son gabarit, son menu et sa feuille de style (`docs/layouts/`, `docs/partials/`, `docs/pages/docs.css`), et une nouvelle page d'accueil.

### Modifié
- La documentation est construite par `aurora site docs -o site`. Ses pages passent de `docs/` à `docs/pages/`.
- Guide de démarrage : l'installation par npm et unpkg, qui ne fonctionnait pas, est remplacée par le sous-module git et jsDelivr.
- `package.json` n'est plus qu'une fiche d'identité : plus de scripts ni de `devDependencies`.

### Corrigé
- Markdown : l'ancre d'un titre contenant `&` ou `<` ne reprend plus le nom de l'entité (`clair-amp-sombre` devient `clair-sombre`).

### Supprimé
- VitePress, Vue et `package-lock.json` : il ne reste plus aucun paquet npm dans le dépôt. Les scripts `npm run docs:dev`, `docs:build` et `docs:preview` disparaissent.

## 2.1.0 — 2026-12-03 · « Markdown »

### Ajouté
- Convertisseur Markdown → HTML dans l'outil `aurora` (`tools/aurora/src/markdown.rs`), toujours sans aucune crate. Première brique du générateur de site qui remplacera VitePress ; elle n'est pas encore reliée à une commande.
- Pris en charge : titres avec ancre (doublons numérotés), paragraphes, blocs de code clôturés avec leur langage, listes à puces et numérotées imbriquées, citations, filets, tableaux, blocs HTML recopiés tels quels, gras, italique, code en ligne, liens, images, liens automatiques.
- Tests : 27 cas, dont la conversion de toute la documentation des composants et l'absence de panique sur des documents tronqués.

## 2.0.0 — 2026-12-03 · « Sans Node, sans tiers »

Refonte complète : plus de Node pour construire, plus aucune requête vers un tiers, un framework découpé en modules et bâti sur le CSS et le HTML natifs.

### Rupture
- **Navigateurs** : Chrome/Edge 123, Firefox 120, Safari 17.5 au minimum. `dist/aurora.min.css` n'est plus transpilé : le nesting CSS, les `@layer` et `light-dark()` sont livrés tels quels. Le fichier passe de 231 Ko à 144 Ko.
- Le build Vite + PostCSS est supprimé ; les scripts `npm run dev`, `build` et `preview` n'existent plus.
- `dist/aurora.min.css` référence les polices par `../fonts/…` : le dossier `fonts/` doit être déployé à côté de `dist/`.
- **Material Symbols Outlined** n'est fournie qu'en graisse 400 (les graisses 100 à 700 ne sont plus disponibles).
- Polices : `--la-font-display` et `--la-font-mono` désignent Recursive ; `--la-font-sans` utilise la police du système (Inter, Special Gothic Expanded One et JetBrains Mono n'étaient pas fournies).
- Les 24 photos Unsplash des thèmes (`--la-hero-image`) sont supprimées. La variable reste lue par `blog.css`, avec le dégradé du thème en repli ; à vous de la définir avec une image que vous hébergez.
- Accordéon : `src/js/accordion.js` et le balisage `.la-accordion-trigger` / `aria-expanded` sont remplacés par `<details>`.
- Modale : l'API `new Modal(element)`, `open()`, `close()` et `Modal.initAll()` disparaît ; utilisez `dialog.showModal()` et `dialog.close()`. Plus de classes `is-open` ni `la-modal-open`.
- `src/theme-switcher.js` est un module ES ; il se charge avec `<script type="module">`. `window.LunarThemes` reste disponible.
- `src/modal.css` devient `src/components/modal.css`.

### Ajouté
- Outil `aurora` (`tools/aurora/`), écrit en Rust avec la seule bibliothèque standard, sans aucune crate.
- `aurora css` : résolution des `@import` (layers, `supports()`, requêtes média, imbrication, détection de cycles, erreurs positionnées `fichier:ligne:colonne`) et minification par jetons, sans réécriture des valeurs. Garde-fous : fichier importé aux blocs non fermés refusé, `@import` distant placé après du contenu local refusé, sortie qui écraserait un fichier source refusée.
- `aurora serve` : serveur statique local pour ouvrir les exemples. Il n'écoute que sur `127.0.0.1`, ne sert aucun fichier caché et rejette tout en-tête `Host` non local.
- Police **Recursive** embarquée (`fonts/`, `src/fonts.css`) : un seul fichier variable pour les titres et le code, du sans au monospace par l'axe `MONO`. Nouveaux tokens `--la-font-display-settings` et `--la-font-mono-settings`.
- Module optionnel `src/emoji.css` : Noto Color Emoji en 11 tranches chargées à la demande. Sans lui, les émojis restent ceux du système. Nouveau token `--la-font-emoji`.
- Licences et provenance des polices dans `fonts/README.md` et `fonts/licenses/`.
- **À la carte** : un fichier par thème dans `src/themes/` et un fichier par composant dans `src/components/`, pour composer sa propre entrée avec les seules briques utilisées (voir le README).
- Composant **accordéon** (`src/components/accordion.css`) bâti sur `<details>` / `<summary>` : aucun JavaScript, panneaux exclusifs par l'attribut `name`, dépliage animé là où le navigateur le permet.
- Modale pilotée par le HTML : `commandfor` + `command="show-modal"` pour ouvrir, `<form method="dialog">` ou `command="close"` pour fermer, `closedby="any"` pour fermer au clic sur le fond.
- Tests : jetons identiques avant et après minification, idempotence, `dist/` à jour et sous le budget de poids, aucune `url()` distante, chaque police référencée présente dans le dépôt, pages d'exemple sans chargement tiers, index de modules complets, chaque module compilable seul ; dans Chromium, comparaison par captures entre sources et bundle, modale et accordéon natifs.
- Intégration continue GitHub Actions : format, clippy, tests, build, contrôle « zéro dépendance ».

### Modifié
- Les couleurs des modes clair et sombre sont écrites une seule fois avec `light-dark(clair, sombre)`. Le mode se choisit par `color-scheme` : celui du système par défaut, `data-theme="light"` ou `"dark"` pour le forcer, sur la page comme sur un simple bloc.
- **Material Symbols Outlined** est servie depuis `fonts/` et non plus depuis Google Fonts ; le fichier passe de 3,5 Mo à 325 Ko, et `font-display` passe à `block` pour ne pas afficher le nom de l'icône pendant le chargement.
- Les titres `.la-h1` à `.la-h6` utilisent `--la-font-display` (Recursive).
- `src/themes.css` et `src/components.css` deviennent des index qui importent leurs modules ; l'ordre des règles est inchangé.
- `src/js/modal.js` n'est plus qu'un repli pour les navigateurs sans `commandfor` ni `closedby`. Les attributs `data-open-modal` et `data-close-modal` restent pris en charge.
- Animation de la modale en CSS seul (`@starting-style`), blocage du défilement de la page par `:has()`.
- Pages d'exemple : plus aucun appel à Google Fonts, jsDelivr ni unpkg ; elles chargent `dist/` et `src/` par chemins relatifs.
- README : la commande `npm install lunar-aurora` et les liens unpkg, qui ne fonctionnaient pas (paquet non publié), sont remplacés par jsDelivr et l'auto-hébergement. `docs/components/interactive.md` réécrit.

### Corrigé
- Sur un système en mode sombre, les couleurs sombres de base écrasaient celles des thèmes nommés : un thème clair (`8bits`, `mono`, `win95`…) s'affichait avec des fonds sombres, et un thème sombre (`cyberpunk`…) perdait ses propres surfaces. Chaque thème nommé déclare maintenant son mode et rend de la même façon quel que soit le système.
- `data-theme="light"` sur un bloc d'une page sombre repasse réellement ce bloc en clair, et `data-theme` règle aussi le rendu des éléments natifs (champs, barres de défilement).
- Contraste réduit (`prefers-contrast: less`) : les couleurs claires ne s'appliquent plus à une page forcée en sombre.
- `src/aurora.js` ne se chargeait pas : il importait un export par défaut que `theme-switcher.js` ne fournissait pas. Les onglets, les modales et les alertes refermables ne réagissaient donc pas.
- La modale était transparente : `dialog.la-modal` annulait le fond de `.la-card`. Elle a maintenant sa propre surface (fond, bordure, ombre, largeur maximale).

### Supprimé
- `vite.config.js`, `postcss.config.cjs` et les dépendances `vite`, `postcss`, `postcss-cli`, `postcss-import`, `postcss-preset-env`, `cssnano`, `autoprefixer`. Seul VitePress subsiste, pour la documentation.
- `src/themes/_dark-vars.css`, qui n'était importé nulle part.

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
