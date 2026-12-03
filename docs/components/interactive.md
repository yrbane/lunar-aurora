# Composants interactifs

Lunar Aurora s'appuie d'abord sur le HTML natif : la modale est un `<dialog>`, l'accordéon un
`<details>`. Ils fonctionnent sans JavaScript. Seuls les onglets et la fermeture des alertes ont
besoin d'un script.

| Composant | Élément natif | JavaScript |
|---|---|---|
| Modale | `<dialog>` | aucun dans les navigateurs récents ; `src/js/modal.js` en repli |
| Accordéon | `<details>` / `<summary>` | aucun |
| Menu déroulant | `<details>` / `<summary>` | aucun (voir [Surcouches](overlays.md)) |
| Onglets | rôles ARIA | `src/js/tabs.js` |
| Alerte refermable | — | `src/js/dismissible.js` |

## Script

```html
<script type="module" src="vendor/lunar-aurora/src/aurora.js"></script>
```

`aurora.js` active les onglets, les alertes refermables, le sélecteur de thème et le repli des
modales. Chaque module de `src/js/` s'importe aussi seul.

## Modale

Le bouton désigne la modale par `commandfor` et dit quoi faire par `command`. Le navigateur gère le
piège à focus, la touche Échap et le retour du focus sur le bouton à la fermeture.

```html
<button class="la-btn primary" type="button" commandfor="ma-modale" command="show-modal">Ouvrir</button>

<dialog id="ma-modale" class="la-modal la-card" closedby="any" aria-labelledby="ma-modale-titre">
    <div class="la-card-body">
        <h2 id="ma-modale-titre">Confirmer</h2>
        <p>Voulez-vous continuer ?</p>
        <form method="dialog">
            <button class="la-btn ghost" value="non">Annuler</button>
            <button class="la-btn primary" value="oui">Continuer</button>
        </form>
    </div>
</dialog>
```

- `<form method="dialog">` ferme la modale ; la valeur du bouton se lit dans `dialog.returnValue`.
- `command="close"` sur un bouton ferme aussi la modale, hors formulaire.
- `closedby="any"` ferme au clic sur le fond. Sans cet attribut, seuls Échap et les boutons ferment.
- La page ne défile pas derrière une modale ouverte, et l'ouverture est animée, en CSS seul.

**Navigateurs** : `commandfor` et `closedby` sont récents (Chrome 135, Firefox 144, Safari 26.2
pour le premier). `src/js/modal.js` les reproduit ailleurs : chargez-le, ou `aurora.js`, tant que
vous visez des navigateurs plus anciens. Les attributs `data-open-modal="id"` et `data-close-modal`
des versions précédentes restent pris en charge par ce module.

## Accordéon

```html
<div class="la-accordion">
    <details class="la-accordion-item" name="faq" open>
        <summary>Première question</summary>
        <div class="la-accordion-body">Réponse…</div>
    </details>
    <details class="la-accordion-item" name="faq">
        <summary>Deuxième question</summary>
        <div class="la-accordion-body">Réponse…</div>
    </details>
</div>
```

- Un même attribut `name` rend les panneaux exclusifs : en ouvrir un referme les autres. Retirez-le
  pour laisser plusieurs panneaux ouverts.
- `open` ouvre un panneau au chargement.
- Le contenu replié reste trouvable par la recherche du navigateur, qui déplie le bon panneau.
- Le dépliage est animé là où le navigateur le permet ; ailleurs il est immédiat.

L'ancien balisage (`.la-accordion-trigger`, `aria-expanded`, `src/js/accordion.js`) est supprimé.

## Onglets

Il n'existe pas d'élément natif pour les onglets : la structure se décrit avec les rôles ARIA et
`src/js/tabs.js` gère le clic et les flèches du clavier.

```html
<div class="la-tabs">
    <div role="tablist" class="la-flex la-gap-2">
        <button role="tab" aria-selected="true" aria-controls="panel-1" id="tab-1">Onglet 1</button>
        <button role="tab" aria-selected="false" aria-controls="panel-2" id="tab-2" tabindex="-1">Onglet 2</button>
    </div>

    <div role="tabpanel" id="panel-1" aria-labelledby="tab-1">Contenu 1</div>
    <div role="tabpanel" id="panel-2" aria-labelledby="tab-2" hidden>Contenu 2</div>
</div>
```
