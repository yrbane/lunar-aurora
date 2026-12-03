# Getting Started

Bienvenue dans la documentation de **Lunar Aurora**.

## Installation

En sous-module git (recommandé : tout est servi par votre site, polices comprises) :

```bash
git submodule add https://github.com/yrbane/lunar-aurora vendor/lunar-aurora
```

```html
<link rel="stylesheet" href="vendor/lunar-aurora/dist/aurora.min.css">
```

Le dossier `fonts/` doit rester à côté de `dist/`.

Via CDN (pour le prototypage rapide), en épinglant une version :

```html
<link rel="stylesheet" href="https://cdn.jsdelivr.net/gh/yrbane/lunar-aurora@v2.2.0/dist/aurora.min.css">
```

## Utilisation de base

Lunar Aurora utilise des classes utilitaires et des composants sémantiques.

```html
<button class="la-btn primary">Click me</button>
```
