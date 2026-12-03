# Polices embarquées

Aucune police n'est chargée depuis un service tiers. Les fichiers ci-dessous sont servis depuis ce dossier.

| Police | Fichiers | Poids total | Version | Licence |
|---|---|---|---|---|
| Recursive (variable : wght, slnt, MONO, CASL, CRSV) | `recursive-*.woff2` | 682392 octets | Google Fonts, relevé le 2026-12-03 | [OFL 1.1](licenses/OFL-Recursive.txt) |
| Material Symbols Outlined (graisse 400) | `material-symbols-outlined.woff2` | 325328 octets | v389 | [Apache 2.0](licenses/Apache-2.0-MaterialSymbols.txt) |
| Noto Color Emoji (module optionnel `src/emoji.css`) | `noto-color-emoji-*.woff2` | 2084740 octets | v50 | [OFL 1.1](licenses/OFL-NotoColorEmoji.txt) |

Les fichiers sont ceux que distribue Google Fonts, déjà découpés par jeu de caractères
(`unicode-range`) : le navigateur ne télécharge que les tranches utiles à la page.
Ils ne sont ni modifiés ni renommés en interne (les noms de famille réservés sont conservés).
