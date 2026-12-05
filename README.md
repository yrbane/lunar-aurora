# Lunar Aurora

<div align="center">

```
██╗     ██╗   ██╗███╗   ██╗ █████╗ ██████╗
██║     ██║   ██║████╗  ██║██╔══██╗██╔══██╗
██║     ██║   ██║██╔██╗ ██║███████║██████╔╝
██║     ██║   ██║██║╚██╗██║██╔══██║██╔══██╗
███████╗╚██████╔╝██║ ╚████║██║  ██║██║  ██║
╚══════╝ ╚═════╝ ╚═╝  ╚═══╝╚═╝  ╚═╝╚═╝  ╚═╝

 █████╗ ██╗   ██╗██████╗  ██████╗ ██████╗  █████╗
██╔══██╗██║   ██║██╔══██╗██╔═══██╗██╔══██╗██╔══██╗
███████║██║   ██║██████╔╝██║   ██║██████╔╝███████║
██╔══██║██║   ██║██╔══██╗██║   ██║██╔══██╗██╔══██║
██║  ██║╚██████╔╝██║  ██║╚██████╔╝██║  ██║██║  ██║
╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝
```

**Framework CSS moderne utilisant les techniques les plus avant-gardistes**

[![License: MIT](https://img.shields.io/badge/License-MIT-violet.svg)](https://opensource.org/licenses/MIT)
[![CSS](https://img.shields.io/badge/CSS-Modern-blue.svg)](https://developer.mozilla.org/en-US/docs/Web/CSS)
[![Build Status](https://img.shields.io/badge/build-passing-brightgreen.svg)]()

</div>

## ✨ Fonctionnalités

- **Espace colorimétrique OKLCH** - Couleurs perceptuellement uniformes et syntaxe relative
- **30+ Thèmes** - Dark, Cyberpunk, Aurora, Hacker, 8-bits, et bien plus
- **Outil `aurora` en Rust** - Bundle, minification et serveur de dev, sans aucune dépendance (ni Node, ni crate)
- **Icônes SVG Autonomes** - Icônes en masques CSS (`icons.css`), stylisables et sans requête tierce
- **HTML natif d'abord** - modale en `<dialog>`, accordéon et menu en `<details>`, sans JavaScript ; un script léger pour les onglets
- **CSS Nesting & Layers** - Architecture propre et sans conflits
- **Container Queries** - Responsivité au niveau des composants
- **Propriétés Logiques** - Support RTL (Right-to-Left) natif

## 🚀 Démarrage

### Utilisation via CDN

```html
<link rel="stylesheet" href="https://cdn.jsdelivr.net/gh/yrbane/lunar-aurora@v2.8.0/dist/aurora.min.css">
<script type="module" src="https://cdn.jsdelivr.net/gh/yrbane/lunar-aurora@v2.8.0/src/aurora.js"></script>
```

Le script est optionnel : il initialise les composants interactifs (onglets, accordéons, modales,
sélecteur de thème). Épinglez toujours une version (`@v2.8.0`) plutôt que `@main`.

### Auto-hébergement

Copiez `dist/aurora.min.css` (et `src/aurora.js` avec le dossier `src/js/` si vous utilisez les
composants interactifs) dans votre projet, ou ajoutez le dépôt en sous-module git :

```bash
git submodule add https://github.com/yrbane/lunar-aurora.git vendor/lunar-aurora
```

Lunar Aurora n'est pas publié sur npm.

### Polices embarquées, aucune requête tierce

Lunar Aurora ne charge rien depuis un service tiers : les polices sont dans `fonts/` et la
feuille de style les référence par un chemin relatif (`../fonts/…`). Copiez donc `fonts/` à côté
de `dist/` (ou de `src/`) quand vous hébergez le framework vous-même.

| Police | Rôle | Poids | Chargée |
|---|---|---|---|
| Recursive (variable) | Titres et code, un seul fichier | 305 Ko (latin) | si la page a un titre ou du code |
| Material Symbols Outlined | Icônes `.la-icon`, graisse 400 | 325 Ko | si la page affiche une icône |
| Noto Color Emoji | Émojis identiques partout | 2 Mo en 11 tranches | seulement avec `src/emoji.css` |

Le texte courant utilise la police du système (`system-ui`) : il s'affiche sans téléchargement.

Recursive passe du sans au monospace par l'axe `MONO` ; les réglages vivent dans des tokens :

```css
:root {
    --la-font-display-settings: 'MONO' 0, 'CASL' 0.5; /* titres un peu plus décontractés */
}
.mon-bloc {
    font-family: var(--la-font-mono);
    font-variation-settings: var(--la-font-mono-settings);
}
```

Par défaut, les émojis sont ceux du système. Pour le même rendu sur tous les appareils, ajoutez
le module optionnel :

```html
<link rel="stylesheet" href="vendor/lunar-aurora/src/emoji.css">
```

Licences et provenance : [`fonts/README.md`](fonts/README.md).

### À la carte

`aurora.css` embarque tout. Pour un site, écrivez plutôt votre propre entrée avec les seules
briques utilisées : chaque thème (`src/themes/`) et chaque composant (`src/components/`) est un
fichier indépendant.

```css
/* site.css */
@layer reset, tokens, themes, typography, layout, components, utilities;

@import url('vendor/lunar-aurora/src/tokens.css') layer(tokens);
@import url('vendor/lunar-aurora/src/themes/base.css') layer(themes);        /* clair + sombre */
@import url('vendor/lunar-aurora/src/themes/ocean.css') layer(themes);       /* un thème en plus */
@import url('vendor/lunar-aurora/src/themes/preferences.css') layer(themes); /* contraste, mouvement */
@import url('vendor/lunar-aurora/src/reset.css') layer(reset);
@import url('vendor/lunar-aurora/src/typography.css') layer(typography);
@import url('vendor/lunar-aurora/src/fonts.css') layer(typography);
@import url('vendor/lunar-aurora/src/layout.css') layer(layout);
@import url('vendor/lunar-aurora/src/components/button.css') layer(components);
@import url('vendor/lunar-aurora/src/components/card.css') layer(components);
```

```bash
aurora css site.css -o public/site.min.css
```

Tokens, thème de base, reset et boutons pèsent moins du quart du bundle complet. Dans `themes/`,
gardez `base.css` en premier et `preferences.css` en dernier. Les `url()` des polices ne sont pas
réécrites : placez la sortie de façon que `../fonts/` pointe vers le dossier `fonts/`.

## 🛠️ Développement

Seul prérequis : une toolchain Rust récente (edition 2024). L'outil `aurora` vit dans
`tools/aurora/` et n'utilise que la bibliothèque standard.

```bash
git clone https://github.com/yrbane/lunar-aurora.git
cd lunar-aurora
```

Servir le dépôt en local, puis ouvrir http://127.0.0.1:3001/examples/index.html :

```bash
cargo run -p aurora -- serve .
```

Régénérer `dist/aurora.min.css` (à faire après toute modification de `src/`) :

```bash
cargo run --release -p aurora -- css src/aurora.css -o dist/aurora.min.css
```

Lancer les tests ; ils vérifient aussi que `dist/` est à jour :

```bash
cargo test
```

Comparer le rendu des sources et du bundle par captures d'écran (Chromium requis) :

```bash
cargo test -p aurora --test e2e_screenshots -- --ignored
cargo test -p aurora --test e2e_contrast -- --ignored      # contrastes AA de tous les thèmes, repos et survol
```

`aurora css` résout les `@import` (layers, `supports()`, requêtes média) et retire espaces et
commentaires inutiles. Il ne transpile rien et ne réécrit aucune valeur. Il refuse un fichier importé
dont les blocs ne sont pas fermés, et n'écrase jamais un fichier source.

`aurora serve` est un serveur de développement : il n'écoute que sur `127.0.0.1`, ne sert aucun
fichier caché (`.git`, `.env`) et rejette les requêtes dont l'en-tête `Host` n'est pas local.
Si le dossier servi contient une page `404.html`, elle répond aux adresses inconnues, avec le
code 404, comme chez un hébergeur statique.

### Générateur de site

`aurora site <src> -o <out>` construit un site statique. La documentation du dépôt (`docs/`) est
construite ainsi, sans Node :

```bash
cargo run -p aurora -- site docs -o site
cargo run -p aurora -- serve .          # puis http://127.0.0.1:3001/site/
```

```
<src>/pages/      pages .md et .html ; tout autre fichier est copié tel quel
<src>/layouts/    gabarits (default.html par défaut)
<src>/partials/   fragments
<src>/site.conf   variables communes à toutes les pages (clé: valeur)
```

- Une page peut commencer par un en-tête `clé: valeur` entre deux lignes `---` : `title` fixe le
  titre (à défaut, le premier `# Titre`, puis le nom du fichier), `layout` choisit le gabarit
  (`none` pour s'en passer), toute autre clé devient une variable.
- Dans les gabarits, les fragments et les pages HTML : `{{ nom }}` insère une variable échappée,
  `{{ content }}` le contenu de la page, `{{> nom }}` le fragment `partials/nom.html`, `\{{` une
  double accolade littérale. Variables fournies : `title`, `content`, `url`, et `root`, le préfixe
  relatif vers la racine du site (`href="{{ root }}css/site.css"`).
- `{{ nom | json }}` échappe la variable pour une chaîne JSON placée dans un `<script>` (données
  structurées JSON-LD) : `"name": "{{ name | json }}"`.
- `site.conf` centralise ce qui décrit le site (nom, langue, éditeur…) : chaque ligne `clé: valeur`
  devient une variable, que l'en-tête d'une page peut redéfinir.
- Si `site.conf` contient `url: https://exemple.org`, chaque page reçoit les variables `site_url`
  (l'adresse du site, terminée par `/`) et `canonical` (son adresse complète) et un `sitemap.xml` est écrit. `sitemap: false` dans l'en-tête d'une page
  l'en exclut ; un `pages/sitemap.xml` écrit à la main garde la priorité.
- Le corps d'une page Markdown n'est un gabarit que si son en-tête contient `template: true`. Ses
  liens vers d'autres pages `.md` pointent sur leur version `.html`.
- Les fichiers et dossiers cachés de `pages/` ne sont pas copiés, sauf `.well-known/`.
- Le Markdown est un contenu d'auteur : le HTML qu'il contient est recopié tel quel. Sous-ensemble
  pris en charge : titres avec ancre, listes imbriquées, blocs de code clôturés, tableaux,
  citations, gras, italique, code, liens, images. Toute ligne qui commence par une balise ouvre un
  bloc HTML, jusqu'à la ligne vide suivante.
- Une variable inconnue, un fragment ou un gabarit absent arrêtent la construction avec
  `fichier:ligne`. Le dossier de sortie n'est jamais vidé : les fichiers y sont écrasés un à un.

Pas encore là : rechargement à chaud, noms de fichiers hachés.

### Contrôle d'un site

`aurora check <dir>` relit les pages `.html` d'un site construit et sort en erreur au moindre défaut,
chacun donné sous la forme `fichier:ligne: message` :

```bash
cargo run -p aurora -- check site
```

- **Liens et ressources** : chaque `href` et `src` local mène à un fichier qui existe, et chaque
  ancre `#id` à un élément de la page visée.
- **Aucun tiers** : un script, une feuille de style, une image ou un cadre chargé depuis un autre
  site est une erreur. Les liens sortants ordinaires restent permis.
- **Bases de la page** : `<html lang>`, `<meta charset>`, `<meta name="viewport">`, `<title>` non vide.
- **Images** : attribut `alt` présent (vide pour une image décorative).
- **Identifiants** : pas d'`id` en double.

Le contrôle porte sur le HTML écrit : il ne voit ni ce qu'un script ajoute à la page, ni les
ressources appelées depuis une feuille de style (celles du framework ont leur propre test).

## 📦 Structure

```
lunar-aurora/
├── dist/
│   └── aurora.min.css      # Bundle CSS minifié, généré par `aurora css`
├── src/                    # Code source
│   ├── themes/             # Définitions des thèmes
│   ├── js/                 # Onglets, alertes refermables, repli des modales
│   ├── aurora.css          # Point d'entrée CSS
│   ├── aurora.js           # Point d'entrée JS (modules ES natifs)
│   ├── icons.css           # Système d'icônes SVG
│   └── ...
├── tools/aurora/           # Outil Rust : bundle, minification, générateur et contrôle de site, serveur de dev
├── examples/               # Page de démo
└── docs/                   # Documentation, construite par `aurora site`
```

## 🎨 Thèmes

Changez de thème via l'attribut `data-theme` sur `<html>` ou via JavaScript.

Sans attribut, la page suit le mode clair ou sombre du système. `data-theme="light"` et
`data-theme="dark"` forcent un mode, sur la page entière ou sur un simple bloc
(`<section data-theme="dark">`). Chaque couleur est écrite une seule fois avec
`light-dark(clair, sombre)` ; pour vos propres couleurs :

```css
.mon-bloc { background: light-dark(oklch(98% 0 0), oklch(18% 0 0)); }
```


```html
<html data-theme="cyberpunk">
```

```js
import LunarAurora from 'lunar-aurora';

// Changer de thème
LunarAurora.Themes.setTheme('ocean');

// Obtenir le thème actuel
const current = LunarAurora.Themes.getTheme();
```

### Texte coloré et contraste

Une couleur de thème n'est pas toujours lisible une fois employée comme texte. Chaque couleur a
donc sa variante de texte, de même teinte mais de clarté bornée pour atteindre 4,5 pour 1 sur les
surfaces :

```css
.mon-lien   { color: var(--la-primary-text); }      /* et non var(--la-primary) */
.mon-erreur { color: var(--la-error-text); }
```

Existent `--la-primary-text`, `--la-secondary-text`, `--la-accent-text`, `--la-success-text`,
`--la-warning-text`, `--la-error-text` et `--la-info-text`. `--la-primary` et les autres restent
les couleurs de fond, de bordure et de décor. Sur un fond coloré, `--la-text-on-primary` vaut
blanc ou noir selon la luminance de `--la-primary`.

Un thème dont les surfaces ne sont ni très claires ni très sombres resserre les bornes :
`--la-ink-max` (clarté maximale du texte en mode clair, 0,45 par défaut) et `--la-ink-min`
(clarté minimale en mode sombre, 0,78 par défaut).

Le test `e2e_contrast` mesure ces contrastes sous chaque thème. Il couvre le texte courant et
atténué, les liens, le code, les boutons, les badges, les étiquettes et la pagination, au repos et
au survol ; les autres composants, le focus et les éléments non textuels ne sont pas mesurés.

## 🧩 Composants

Le framework inclut des composants purement CSS et des composants interactifs (JS).

- **Boutons, Badges, Avatars, Chips** (CSS pur)
- **Cartes** (CSS pur — élevée, contourée, verre dépoli, cliquable)
- **Formulaires** — champs, listes, cases, radios, **interrupteurs** (CSS pur)
- **Tableaux de données** (CSS pur — densités, zébrage, en-tête figé, colonnes triables)
- **Statistiques & états vides** (CSS pur — tuiles de KPI avec tendance, écrans « rien à afficher »)
- **Navigation** — fil d'Ariane, pagination (CSS pur)
- **Retours utilisateur** — alertes, notifications éphémères, barres de progression (CSS pur)
- **Surcouches** — infobulles, menus déroulants sur `<details>` natif (CSS pur)
- **Tabs** (JS + Accessibilité)
- **Accordéons** (`<details>` natif, sans JavaScript)
- **Modales** (`<dialog>` natif, ouvertes par `commandfor`)

Voir la [documentation complète](https://yrbane.github.io/lunar-aurora/) pour plus de détails.

## 🌍 Navigateurs Supportés

Lunar Aurora utilise des fonctionnalités CSS modernes (Layers, Nesting, OKLCH, `light-dark()`).
Depuis la 2.0.0, `dist/aurora.min.css` n'est plus transpilé : ces fonctionnalités doivent être
prises en charge nativement par le navigateur. `light-dark()` fixe le
plancher (« Baseline » depuis mai 2024).

| Navigateur | Version minimum |
|------------|-----------------|
| Chrome     | 123+            |
| Firefox    | 120+            |
| Safari     | 17.5+           |
| Edge       | 123+            |

## 📐 Conventions

Les conventions du projet (dépendances, sécurité, architecture CSS) sont documentées dans
[docs/GUIDELINES.md](docs/GUIDELINES.md).

## Licence

MIT License - voir le fichier [LICENSE](LICENSE) pour plus de détails.

---

<div align="center">
Fait avec 💜 pour l'écosystème Lunar
</div>