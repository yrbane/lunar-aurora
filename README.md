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
- **Composants JS Headless** - Tabs, Accordéons, Modales accessibles et légers
- **CSS Nesting & Layers** - Architecture propre et sans conflits
- **Container Queries** - Responsivité au niveau des composants
- **Propriétés Logiques** - Support RTL (Right-to-Left) natif

## 🚀 Démarrage

### Utilisation via CDN

```html
<link rel="stylesheet" href="https://cdn.jsdelivr.net/gh/yrbane/lunar-aurora@v2.0.0/dist/aurora.min.css">
<script type="module" src="https://cdn.jsdelivr.net/gh/yrbane/lunar-aurora@v2.0.0/src/aurora.js"></script>
```

Le script est optionnel : il initialise les composants interactifs (onglets, accordéons, modales,
sélecteur de thème). Épinglez toujours une version (`@v2.0.0`) plutôt que `@main`.

### Auto-hébergement

Copiez `dist/aurora.min.css` (et `src/aurora.js` avec le dossier `src/js/` si vous utilisez les
composants interactifs) dans votre projet, ou ajoutez le dépôt en sous-module git :

```bash
git submodule add https://github.com/yrbane/lunar-aurora.git vendor/lunar-aurora
```

Lunar Aurora n'est pas publié sur npm.

### Auto-héberger la police d'icônes

`aurora.css` charge « Material Symbols Outlined » depuis Google Fonts via `src/icons-font.css`.
Avec une CSP stricte ou pour éviter toute requête tierce, importez les couches sans ce fichier
et déclarez votre propre `@font-face` (police auto-hébergée) :

```css
@import 'vendor/lunar-aurora/src/tokens.css' layer(tokens);
@import 'vendor/lunar-aurora/src/themes.css' layer(themes);
@import 'vendor/lunar-aurora/src/reset.css' layer(reset);
@import 'vendor/lunar-aurora/src/typography.css' layer(typography);
/* pas de icons-font.css : votre @font-face « Material Symbols Outlined » ici */
@import 'vendor/lunar-aurora/src/layout.css' layer(layout);
@import 'vendor/lunar-aurora/src/components.css' layer(components);
```

Puis assemblez votre feuille avec l'outil : `aurora css votre-entree.css -o votre-sortie.css`.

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
```

`aurora css` résout les `@import` (layers, `supports()`, requêtes média) et retire espaces et
commentaires inutiles. Il ne transpile rien et ne réécrit aucune valeur. Il refuse un fichier importé
dont les blocs ne sont pas fermés, et n'écrase jamais un fichier source.

`aurora serve` est un serveur de développement : il n'écoute que sur `127.0.0.1`, ne sert aucun
fichier caché (`.git`, `.env`) et rejette les requêtes dont l'en-tête `Host` n'est pas local.

La documentation utilise encore VitePress, seul reste de Node dans le dépôt, en attendant son
remplacement : `npm install` puis `npm run docs:dev`.

## 📦 Structure

```
lunar-aurora/
├── dist/
│   └── aurora.min.css      # Bundle CSS minifié, généré par `aurora css`
├── src/                    # Code source
│   ├── themes/             # Définitions des thèmes
│   ├── js/                 # Composants JS (Tabs, Modal...)
│   ├── aurora.css          # Point d'entrée CSS
│   ├── aurora.js           # Point d'entrée JS (modules ES natifs)
│   ├── icons.css           # Système d'icônes SVG
│   └── ...
├── tools/aurora/           # Outil Rust : bundle, minification, serveur de dev
├── examples/               # Page de démo
└── docs/                   # Documentation (VitePress)
```

## 🎨 Thèmes

Changez de thème via l'attribut `data-theme` sur `<html>` ou via JavaScript.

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
- **Accordéons** (JS + Accessibilité)
- **Modales** (JS + `<dialog>` natif)

Voir la [documentation complète](https://yrbane.github.io/lunar-aurora/) pour plus de détails.

## 🌍 Navigateurs Supportés

Lunar Aurora utilise des fonctionnalités CSS modernes (Layers, Nesting, OKLCH). Depuis la 2.0.0,
`dist/aurora.min.css` n'est plus transpilé : ces fonctionnalités doivent être prises en charge
nativement par le navigateur.

| Navigateur | Version minimum |
|------------|-----------------|
| Chrome     | 112+            |
| Firefox    | 117+            |
| Safari     | 16.5+           |
| Edge       | 112+            |

## 📐 Conventions

Les conventions du projet (dépendances, sécurité, architecture CSS) sont documentées dans
[docs/GUIDELINES.md](docs/GUIDELINES.md).

## Licence

MIT License - voir le fichier [LICENSE](LICENSE) pour plus de détails.

---

<div align="center">
Fait avec 💜 pour l'écosystème Lunar
</div>