/* ========================================================
   SoundX Router - Custom Studio Dropdown Controller
   Enhances all <select> controls without breaking existing JS
   ======================================================== */

(function () {
    const CS_CHEVRON_SVG = '<svg class="cs-chevron" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="6 9 12 15 18 9"/></svg>';
    const CS_CHECK_SVG = '<svg class="cs-option-check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="20 6 9 17 4 12"/></svg>';

    let activeState = null; // { selectEl, trigger, menu, listEl, activeIndex }

    function syncTriggerLabel(selectEl) {
        if (!selectEl || !selectEl._csTrigger) return;
        const labelEl = selectEl._csTrigger.querySelector('.cs-trigger-label');
        if (!labelEl) return;
        const opt = selectEl.selectedIndex >= 0 ? selectEl.options[selectEl.selectedIndex] : null;
        const text = opt ? opt.textContent : '';
        labelEl.textContent = text;
        selectEl._csTrigger.title = text;
    }

    function closeActiveCustomSelect(restoreFocus = false) {
        if (!activeState) return;
        const { trigger, menu } = activeState;
        if (trigger) {
            trigger.classList.remove('open');
            trigger.setAttribute('aria-expanded', 'false');
            if (restoreFocus) trigger.focus();
        }
        if (menu && menu.parentNode) {
            menu.parentNode.removeChild(menu);
        }
        activeState = null;
    }

    function selectOptionAtIndex(selectEl, index) {
        if (!selectEl || index < 0 || index >= selectEl.options.length) return;
        const changed = selectEl.selectedIndex !== index;
        selectEl.selectedIndex = index;
        selectEl.value = selectEl.options[index].value;
        syncTriggerLabel(selectEl);
        closeActiveCustomSelect(true);
        if (changed) {
            selectEl.dispatchEvent(new Event('change', { bubbles: true }));
        }
    }

    function positionMenu(trigger, menu, listEl, selectEl) {
        const rect = trigger.getBoundingClientRect();
        const margin = 12;
        const maxDesiredW = Math.min(460, window.innerWidth - margin * 2);

        let longestLen = 0;
        Array.from(selectEl.options).forEach((opt) => {
            if (opt.textContent && opt.textContent.length > longestLen) {
                longestLen = opt.textContent.length;
            }
        });
        const estTextWidth = Math.min(maxDesiredW, Math.max(rect.width, longestLen * 7.4 + 54));
        const menuWidth = Math.min(window.innerWidth - margin * 2, Math.max(rect.width, estTextWidth));

        menu.style.width = `${Math.round(menuWidth)}px`;

        const isRtl = document.documentElement.getAttribute('dir') === 'rtl';
        let left = isRtl ? (rect.right - menuWidth) : rect.left;
        if (left + menuWidth > window.innerWidth - margin) {
            left = window.innerWidth - margin - menuWidth;
        }
        if (left < margin) left = margin;
        menu.style.left = `${Math.round(left)}px`;

        const spaceBelow = window.innerHeight - rect.bottom - margin;
        const spaceAbove = rect.top - margin;
        const openBelow = spaceBelow >= 170 || spaceBelow >= spaceAbove;
        const availH = Math.max(110, Math.min(270, (openBelow ? spaceBelow : spaceAbove) - 6));

        listEl.style.maxHeight = `${Math.round(Math.max(80, availH - 12))}px`;
        menu.classList.toggle('flip-up', !openBelow);

        if (openBelow) {
            menu.style.top = `${Math.round(rect.bottom + 6)}px`;
            menu.style.bottom = 'auto';
        } else {
            const actualH = Math.min(listEl.scrollHeight + 12, availH);
            menu.style.top = `${Math.max(margin, Math.round(rect.top - actualH - 6))}px`;
            menu.style.bottom = 'auto';
        }
    }

    function openCustomSelect(selectEl) {
        if (!selectEl || !selectEl._csTrigger) return;
        const trigger = selectEl._csTrigger;
        if (activeState && activeState.selectEl === selectEl) {
            closeActiveCustomSelect(false);
            return;
        }
        closeActiveCustomSelect(false);

        const menu = document.createElement('div');
        menu.className = 'cs-menu';

        const listEl = document.createElement('div');
        listEl.className = 'cs-menu-list';
        listEl.setAttribute('role', 'listbox');
        menu.appendChild(listEl);

        const selectedIdx = selectEl.selectedIndex >= 0 ? selectEl.selectedIndex : 0;
        Array.from(selectEl.options).forEach((opt, idx) => {
            const btn = document.createElement('button');
            btn.type = 'button';
            btn.className = 'cs-option' + (idx === selectedIdx ? ' selected active' : '');
            btn.setAttribute('role', 'option');
            btn.setAttribute('aria-selected', idx === selectedIdx ? 'true' : 'false');
            btn.title = opt.textContent || '';

            const span = document.createElement('span');
            span.className = 'cs-option-text';
            span.textContent = opt.textContent || '';
            btn.appendChild(span);
            btn.insertAdjacentHTML('beforeend', CS_CHECK_SVG);

            btn.addEventListener('mousedown', (ev) => {
                ev.preventDefault();
                ev.stopPropagation();
            });
            btn.addEventListener('click', (ev) => {
                ev.preventDefault();
                ev.stopPropagation();
                selectOptionAtIndex(selectEl, idx);
            });
            listEl.appendChild(btn);
        });

        document.body.appendChild(menu);
        positionMenu(trigger, menu, listEl, selectEl);

        const activeOpt = listEl.children[selectedIdx];
        if (activeOpt && typeof activeOpt.scrollIntoView === 'function') {
            activeOpt.scrollIntoView({ block: 'nearest' });
        }

        trigger.classList.add('open');
        trigger.setAttribute('aria-expanded', 'true');
        activeState = { selectEl, trigger, menu, listEl, activeIndex: selectedIdx };
    }

    function enhanceCustomSelect(selectEl) {
        if (!selectEl) return;
        if (selectEl.dataset.csEnhanced === '1') {
            syncTriggerLabel(selectEl);
            return;
        }

        selectEl.dataset.csEnhanced = '1';
        selectEl.classList.add('cs-native-hidden');
        if (selectEl.parentElement && selectEl.parentElement.classList.contains('select-wrapper')) {
            selectEl.parentElement.classList.add('cs-enhanced');
        }

        const trigger = document.createElement('button');
        trigger.type = 'button';
        trigger.className = 'cs-trigger';
        trigger.setAttribute('aria-haspopup', 'listbox');
        trigger.setAttribute('aria-expanded', 'false');
        if (selectEl.id) trigger.setAttribute('data-for-select', selectEl.id);

        const labelSpan = document.createElement('span');
        labelSpan.className = 'cs-trigger-label';
        trigger.appendChild(labelSpan);
        trigger.insertAdjacentHTML('beforeend', CS_CHEVRON_SVG);

        selectEl.insertAdjacentElement('afterend', trigger);
        selectEl._csTrigger = trigger;

        syncTriggerLabel(selectEl);

        trigger.addEventListener('click', (ev) => {
            ev.preventDefault();
            ev.stopPropagation();
            openCustomSelect(selectEl);
        });

        trigger.addEventListener('keydown', (ev) => {
            if (ev.key === 'ArrowDown' || ev.key === 'ArrowUp') {
                ev.preventDefault();
                if (!activeState || activeState.selectEl !== selectEl) {
                    openCustomSelect(selectEl);
                } else {
                    const count = selectEl.options.length;
                    if (!count) return;
                    const delta = ev.key === 'ArrowDown' ? 1 : -1;
                    const nextIdx = (activeState.activeIndex + delta + count) % count;
                    const opts = activeState.listEl.children;
                    if (opts[activeState.activeIndex]) opts[activeState.activeIndex].classList.remove('active');
                    activeState.activeIndex = nextIdx;
                    if (opts[nextIdx]) {
                        opts[nextIdx].classList.add('active');
                        opts[nextIdx].scrollIntoView({ block: 'nearest' });
                    }
                }
            } else if (ev.key === 'Enter' || ev.key === ' ') {
                if (activeState && activeState.selectEl === selectEl) {
                    ev.preventDefault();
                    selectOptionAtIndex(selectEl, activeState.activeIndex);
                }
            } else if (ev.key === 'Escape') {
                if (activeState) {
                    ev.preventDefault();
                    closeActiveCustomSelect(true);
                }
            }
        });

        selectEl.addEventListener('change', () => {
            syncTriggerLabel(selectEl);
        });

        if (typeof MutationObserver !== 'undefined') {
            const obs = new MutationObserver(() => syncTriggerLabel(selectEl));
            obs.observe(selectEl, { childList: true, subtree: true, characterData: true, attributes: true });
            selectEl._csObserver = obs;
        }
    }

    function enhanceAllCustomSelects(root) {
        const scope = root || document;
        scope.querySelectorAll('select').forEach((sel) => enhanceCustomSelect(sel));
    }

    function refreshCustomSelect(selectEl) {
        if (!selectEl) return;
        if (selectEl.dataset.csEnhanced !== '1') {
            enhanceCustomSelect(selectEl);
            return;
        }
        syncTriggerLabel(selectEl);
        if (activeState && activeState.selectEl === selectEl) {
            closeActiveCustomSelect(false);
        }
    }

    function refreshAllCustomSelects(root) {
        const scope = root || document;
        scope.querySelectorAll('select').forEach((sel) => refreshCustomSelect(sel));
    }

    document.addEventListener('mousedown', (ev) => {
        if (!activeState) return;
        const { trigger, menu } = activeState;
        if ((trigger && trigger.contains(ev.target)) || (menu && menu.contains(ev.target))) {
            return;
        }
        closeActiveCustomSelect(false);
    });

    document.addEventListener('keydown', (ev) => {
        if (ev.key === 'Escape' && activeState) {
            closeActiveCustomSelect(true);
        }
    });

    window.addEventListener('resize', () => closeActiveCustomSelect(false));
    window.addEventListener('scroll', (ev) => {
        if (!activeState) return;
        if (activeState.menu && (ev.target === activeState.menu || activeState.menu.contains(ev.target))) {
            return;
        }
        closeActiveCustomSelect(false);
    }, true);

    window.enhanceCustomSelect = enhanceCustomSelect;
    window.enhanceAllCustomSelects = enhanceAllCustomSelects;
    window.refreshCustomSelect = refreshCustomSelect;
    window.refreshAllCustomSelects = refreshAllCustomSelects;
    window.closeActiveCustomSelect = closeActiveCustomSelect;
})();
