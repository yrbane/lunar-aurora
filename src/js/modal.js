/**
 * Lunar Aurora — Modale
 *
 * Une modale est un <dialog> natif, et le navigateur fait l'essentiel sans script :
 *
 *     <button commandfor="ma-modale" command="show-modal">Ouvrir</button>
 *     <dialog id="ma-modale" class="la-modal" closedby="any">
 *         <form method="dialog"><button>Fermer</button></form>
 *     </dialog>
 *
 * Ce module ne fait que combler ce qui manque à certains navigateurs : les commandes
 * d'invocation (`commandfor`), la fermeture au clic hors de la boîte (`closedby`), et
 * les anciens attributs `data-open-modal` / `data-close-modal`.
 */

/**
 * @typedef {Object} Support
 * @property {boolean} commands  Le navigateur gère `commandfor` / `command`.
 * @property {boolean} closedBy  Le navigateur gère l'attribut `closedby`.
 */

/** @returns {Support} Ce que le navigateur courant sait faire seul. */
function detectSupport() {
    return {
        commands: 'commandForElement' in HTMLButtonElement.prototype,
        closedBy: 'closedBy' in HTMLDialogElement.prototype,
    };
}

/**
 * @param {Element} dialog
 * @param {{clientX: number, clientY: number}} point
 * @returns {boolean} Vrai si le point est hors de la boîte, donc sur le fond.
 */
function isOutside(dialog, point) {
    const box = dialog.getBoundingClientRect();
    return point.clientX < box.left || point.clientX > box.right
        || point.clientY < box.top || point.clientY > box.bottom;
}

export default class Modal {
    /**
     * Applique à un clic ce que le navigateur ne fait pas de lui-même.
     * @param {{target: EventTarget, clientX?: number, clientY?: number}} event
     * @param {Support} [support]
     */
    static handleClick(event, support = detectSupport()) {
        const target = event.target;
        if (!(target instanceof Element)) return;

        const opener = target.closest('[data-open-modal]');
        if (opener) {
            const dialog = document.getElementById(opener.getAttribute('data-open-modal'));
            if (dialog instanceof HTMLDialogElement && !dialog.open) dialog.showModal();
            return;
        }
        const closer = target.closest('[data-close-modal]');
        if (closer) {
            closer.closest('dialog')?.close();
            return;
        }
        if (!support.commands) {
            const button = target.closest('button[commandfor]');
            const dialog = button && document.getElementById(button.getAttribute('commandfor'));
            if (dialog instanceof HTMLDialogElement) {
                const command = button.getAttribute('command');
                if (command === 'show-modal' && !dialog.open) dialog.showModal();
                if (command === 'close') dialog.close();
                return;
            }
        }
        if (!support.closedBy
            && target instanceof HTMLDialogElement
            && target.getAttribute('closedby') === 'any'
            && isOutside(target, event)) {
            target.close();
        }
    }

    /** Écoute les clics du document ; un seul écouteur pour toutes les modales. */
    static init() {
        const support = detectSupport();
        document.addEventListener('click', (event) => Modal.handleClick(event, support));
    }
}
