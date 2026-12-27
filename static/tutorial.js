/* ========================================================
   SoundX Router - Animated Onboarding Tutorial Controller
   ======================================================== */

const TUT_TOTAL_STEPS = 6;
let tutCurrentStep = 0;
let tutIsOpen = false;
let tutDirection = 'next';
let tutVbPollTimer = null;
let tutVbInstalled = false;
let tutVbInRegistry = false;
let tutInstallState = { stage: 'idle', progress: 0, error: null };

function tutMsg(key, params = null) {
    const lang = (typeof currentLang !== 'undefined' && currentLang) ? currentLang : 'en';
    const dict = (typeof TUTORIAL_I18N !== 'undefined' && TUTORIAL_I18N[lang]) ? TUTORIAL_I18N[lang] : (TUTORIAL_I18N ? TUTORIAL_I18N.en : {});
    const fb = (typeof TUTORIAL_I18N !== 'undefined' && TUTORIAL_I18N.en) ? TUTORIAL_I18N.en : {};
    let str = dict[key] || fb[key] || key;
    if (params) {
        Object.keys(params).forEach((k) => {
            str = str.replace(new RegExp(`\\{${k}\\}`, 'g'), params[k]);
        });
    }
    return str;
}

function tutSvg(body, size = 18, stroke = 1.85) {
    return `<svg class="ui-icon" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${stroke}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`;
}

const TUT_ICONS = {
    mic: '<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" y1="19" x2="12" y2="22"/><line x1="8" y1="22" x2="16" y2="22"/>',
    sliders: '<line x1="4" y1="21" x2="4" y2="14"/><line x1="4" y1="10" x2="4" y2="3"/><line x1="12" y1="21" x2="12" y2="12"/><line x1="12" y1="8" x2="12" y2="3"/><line x1="20" y1="21" x2="20" y2="16"/><line x1="20" y1="12" x2="20" y2="3"/><line x1="1" y1="14" x2="7" y2="14"/><line x1="9" y1="8" x2="15" y2="8"/><line x1="17" y1="16" x2="23" y2="16"/>',
    grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
    headphones: '<path d="M3 18v-6a9 9 0 0 1 18 0v6"/><path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3zM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3z"/>',
    speaker: '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/>',
    cable: '<path d="M12 22v-5"/><path d="M9 8V2"/><path d="M15 8V2"/><path d="M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z"/>',
    download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/>',
    refresh: '<polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/>',
    alert: '<path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/>',
    check: '<circle cx="12" cy="12" r="9"/><path class="tut-check-stroke" d="M8.5 12.5l2.5 2.5 5-5.5"/>',
    shield: '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><polyline points="9 12 11 14 15 10"/>',
    external: '<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/><polyline points="15 3 21 3 21 9"/><line x1="10" y1="14" x2="21" y2="3"/>',
    folder: '<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>',
    copy: '<rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>',
    play: '<polygon points="5 3 19 12 5 21 5 3"/>'
};

function tutEscapeHtml(str) {
    return String(str == null ? '' : str)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#39;');
}

function tutBuildOptionsHtml(sourceSelect) {
    if (!sourceSelect || !sourceSelect.options) return '';
    return Array.from(sourceSelect.options).map((opt) => {
        const val = tutEscapeHtml(opt.value);
        const label = tutEscapeHtml(opt.textContent);
        const sel = opt.selected ? ' selected' : '';
        return `<option value="${val}"${sel}>${label}</option>`;
    }).join('');
}

function getTutorialTargetOutputMic() {
    if (typeof getResolvedTargetMicName === 'function') {
        return getResolvedTargetMicName();
    }
    const outSel = document.getElementById('output-select');
    const opt = outSel && outSel.selectedIndex >= 0 ? outSel.options[outSel.selectedIndex] : null;
    const outName = opt && opt.textContent ? opt.textContent.trim() : '';
    const outLow = outName.toLowerCase();
    if (!outName || outLow.includes('cable input') || outLow.includes('soundx router') || outLow.includes('vb-cable')) {
        return 'CABLE Output (VB-Audio Virtual Cable)';
    }
    if (outLow.includes('sonar')) {
        return 'SteelSeries Sonar - Microphone';
    }
    return outName;
}

function isTutorialLoopHazard() {
    const inSel = document.getElementById('input-select');
    const outSel = document.getElementById('output-select');
    const inOpt = inSel && inSel.selectedIndex >= 0 ? inSel.options[inSel.selectedIndex] : null;
    const outOpt = outSel && outSel.selectedIndex >= 0 ? outSel.options[outSel.selectedIndex] : null;
    const inLow = (inOpt ? inOpt.textContent : '').toLowerCase();
    const outLow = (outOpt ? outOpt.textContent : '').toLowerCase();
    return (inLow.includes('cable output') && outLow.includes('cable input')) ||
           (inLow.includes('soundx router out') && outLow.includes('soundx router in')) ||
           (inLow.includes('vb-cable') && outLow.includes('vb-cable'));
}

function syncTutorialLiveControls() {
    if (!tutIsOpen) return;
    const targetMic = getTutorialTargetOutputMic();

    const s3TargetEl = document.getElementById('tut-s3-target-name');
    if (s3TargetEl) s3TargetEl.textContent = targetMic;

    const s3LoopStrip = document.getElementById('tut-s3-loop-strip');
    const s3LoopText = document.getElementById('tut-s3-loop-text');
    if (s3LoopStrip && s3LoopText) {
        const hazard = isTutorialLoopHazard();
        s3LoopStrip.classList.toggle('active-hazard', hazard);
        s3LoopText.textContent = hazard ? tutMsg('s3_loop_detected') : tutMsg('s3_warn_text');
    }

    const finalDevEl = document.getElementById('tut-final-device-name');
    if (finalDevEl) finalDevEl.textContent = targetMic;

    const finalDescEl = document.getElementById('tut-final-mic-desc');
    if (finalDescEl) {
        finalDescEl.innerHTML = tutMsg('s6_final_mic_desc', {
            device: `<strong>${tutEscapeHtml(targetMic)}</strong>`
        });
    }

    const routeBtn = document.getElementById('tut-s6-route-btn');
    if (routeBtn) {
        const runningNow = typeof isRunning !== 'undefined' && Boolean(isRunning);
        routeBtn.classList.toggle('running', runningNow);
        const span = routeBtn.querySelector('span');
        if (span) {
            span.textContent = runningNow ? tutMsg('s6_try_route_stop') : tutMsg('s6_try_route_start');
        }
    }
}

function syncVbStateFromAudioData() {
    if (location.search.indexOf('tutorial_novb=1') > -1) {
        tutVbInstalled = false;
        tutVbInRegistry = false;
        return;
    }
    const scan = (audioData && audioData.soundx_info && audioData.soundx_info.scan) ? audioData.soundx_info.scan : {};
    tutVbInstalled = Boolean(scan.has_vbcable);
    tutVbInRegistry = Boolean(scan.vbcable_in_registry);
}

function stopVbPolling() {
    if (tutVbPollTimer) {
        clearInterval(tutVbPollTimer);
        tutVbPollTimer = null;
    }
}

function startVbPolling() {
    stopVbPolling();
    if (tutVbInstalled) return;
    tutVbPollTimer = setInterval(() => {
        if (!tutIsOpen || tutCurrentStep !== 1) {
            stopVbPolling();
            return;
        }
        pollVBCableStatus(false);
    }, 2000);
}

async function pollVBCableStatus(manual = false) {
    if (location.search.indexOf('tutorial_novb=1') > -1) return;
    try {
        const res = await fetch('/api/vbcable/status');
        if (!res.ok) return;
        const data = await res.json();
        const prevInstalled = tutVbInstalled;
        tutVbInstalled = Boolean(data.vbcable_installed);
        tutVbInRegistry = Boolean(data.vbcable_in_registry);
        if (data.install_state) {
            tutInstallState = data.install_state;
        }

        if (audioData) {
            if (Array.isArray(data.devices)) audioData.devices = data.devices;
            if (Array.isArray(data.host_apis)) audioData.host_apis = data.host_apis;
            if (data.soundx_info) audioData.soundx_info = data.soundx_info;
        }

        if (tutVbInstalled) {
            stopVbPolling();
            if (!prevInstalled && typeof populateDrivers === 'function') {
                populateDrivers();
                if (driverSelect) updateDevices(driverSelect.value);
                if (typeof updateSoundXStatus === 'function' && data.soundx_info) {
                    updateSoundXStatus(data.soundx_info);
                }
                if (typeof showToast === 'function') {
                    showToast(tutMsg('s2_st_installed'), 'success');
                }
            }
        }
        if (tutIsOpen && tutCurrentStep === 1) {
            renderTutorialStep('none');
        } else if (manual && typeof showToast === 'function') {
            showToast(tutMsg(tutVbInstalled ? 's2_st_installed' : 's2_st_registry'), tutVbInstalled ? 'success' : 'info');
        }
    } catch (e) {
        // Silent retry on next poll
    }
}

async function startVBCableInstall() {
    tutInstallState = { stage: 'downloading', progress: 5, error: null };
    if (tutIsOpen && tutCurrentStep === 1) renderTutorialStep('none');
    try {
        const res = await fetch('/api/vbcable/install', { method: 'POST' });
        if (res.ok) {
            tutInstallState = await res.json();
        }
    } catch (e) {
        tutInstallState = { stage: 'error', progress: 0, error: String(e) };
    }
    startVbPolling();
    if (tutIsOpen && tutCurrentStep === 1) renderTutorialStep('none');
}

function buildStepHtml(stepIdx) {
    const langCode = (typeof currentLang !== 'undefined' && currentLang) ? currentLang : 'en';

    if (stepIdx === 0) {
        const langs = (typeof LANGUAGES !== 'undefined' ? LANGUAGES : []).map((l) => `
            <button type="button" class="tut-lang-pill ${l.id === langCode ? 'active' : ''}" data-tut-lang="${l.id}">${l.name}</button>
        `).join('');
        return `
            <div class="tut-header-block">
                <span class="tut-kicker">${tutMsg('s1_badge')}</span>
                <h2 class="tut-title">${tutMsg('s1_title')}</h2>
                <p class="tut-desc">${tutMsg('s1_desc')}</p>
            </div>
            <div class="tut-visual-box">
                <div class="tut-flow">
                    <div class="tut-flow-col">
                        <div class="tut-chip">${tutSvg(TUT_ICONS.mic, 15)}<span>${tutMsg('s1_chip_mic')}</span></div>
                        <div class="tut-chip">${tutSvg(TUT_ICONS.sliders, 15)}<span>${tutMsg('s1_chip_apps')}</span></div>
                        <div class="tut-chip">${tutSvg(TUT_ICONS.grid, 15)}<span>${tutMsg('s1_chip_sb')}</span></div>
                    </div>
                    <div class="tut-flow-wires">
                        <svg width="64" height="84" viewBox="0 0 64 84" aria-hidden="true">
                            <path class="tut-wire-path" d="M2 14 C30 14, 34 42, 62 42"/>
                            <path class="tut-wire-path" d="M2 42 L62 42"/>
                            <path class="tut-wire-path" d="M2 70 C30 70, 34 42, 62 42"/>
                        </svg>
                    </div>
                    <div class="tut-hub-node">
                        <strong>SoundX Router</strong>
                        <span>${(document.querySelector('.version-badge') || {}).textContent || ''}</span>
                    </div>
                    <div class="tut-flow-wires">
                        <svg width="46" height="24" viewBox="0 0 46 24" aria-hidden="true">
                            <path class="tut-wire-path" d="M2 12 L44 12"/>
                        </svg>
                    </div>
                    <div class="tut-dest-node">${tutSvg(TUT_ICONS.speaker, 16)}<span>${tutMsg('s1_chip_dest')}</span></div>
                </div>
            </div>
            <div class="tut-lang-box">
                <span class="tut-lang-label">${tutMsg('s1_lang_label')}</span>
                <div class="tut-lang-pills">${langs}</div>
            </div>
        `;
    }

    if (stepIdx === 1) {
        if (tutVbInstalled) {
            return `
                <div class="tut-header-block">
                    <span class="tut-kicker">${tutMsg('s2_badge')}</span>
                    <h2 class="tut-title">${tutMsg('s2_title_ready')}</h2>
                    <p class="tut-desc">${tutMsg('s2_desc_ready')}</p>
                </div>
                <div class="tut-visual-box">
                    <div class="tut-vb-hero">
                        <div class="tut-vb-orb ready">${tutSvg(TUT_ICONS.check, 30, 2)}</div>
                        <div class="tut-vb-badge">${tutSvg(TUT_ICONS.shield, 15)}<span>${tutMsg('s2_pill_ready')}</span></div>
                    </div>
                </div>
            `;
        }

        const st = tutInstallState || { stage: 'idle', progress: 0, error: null };
        const isBusy = st.stage === 'downloading' || st.stage === 'extracting';
        const isWaiting = st.stage === 'waiting';
        const isFailed = st.stage === 'uac_cancelled' || st.stage === 'fallback_browser' || st.stage === 'error';

        let statusHtml = '';
        if (st.stage === 'downloading') {
            statusHtml = `
                <div class="tut-progress-bar"><div class="tut-progress-fill" style="width:${st.progress || 10}%"></div></div>
                <div class="tut-vb-status">${tutSvg(TUT_ICONS.download, 15)}<span>${tutMsg('s2_st_downloading', { pct: st.progress || 10 })}</span></div>
            `;
        } else if (st.stage === 'extracting') {
            statusHtml = `
                <div class="tut-progress-bar"><div class="tut-progress-fill" style="width:90%"></div></div>
                <div class="tut-vb-status">${tutSvg(TUT_ICONS.cable, 15)}<span>${tutMsg('s2_st_extracting')}</span></div>
            `;
        } else if (isWaiting) {
            statusHtml = `<div class="tut-vb-status">${tutSvg(TUT_ICONS.cable, 15)}<span>${tutMsg('s2_st_waiting')}</span></div>`;
        } else if (st.stage === 'uac_cancelled') {
            statusHtml = `<div class="tut-vb-status warn">${tutSvg(TUT_ICONS.alert, 15)}<span>${tutMsg('s2_st_uac')}</span></div>`;
        } else if (st.stage === 'fallback_browser') {
            statusHtml = `<div class="tut-vb-status warn">${tutSvg(TUT_ICONS.external, 15)}<span>${tutMsg('s2_st_fallback')}</span></div>`;
        } else if (st.stage === 'error') {
            statusHtml = `<div class="tut-vb-status warn">${tutSvg(TUT_ICONS.alert, 15)}<span>${tutMsg('s2_st_error', { msg: st.error || '' })}</span></div>`;
        } else if (tutVbInRegistry) {
            statusHtml = `<div class="tut-vb-status warn">${tutSvg(TUT_ICONS.alert, 15)}<span>${tutMsg('s2_st_registry')}</span></div>`;
        }

        const mainBtnLabel = isFailed ? tutMsg('s2_retry_btn') : tutMsg('s2_install_btn');
        return `
            <div class="tut-header-block">
                <span class="tut-kicker">${tutMsg('s2_badge')}</span>
                <h2 class="tut-title">${tutMsg('s2_title_need')}</h2>
                <p class="tut-desc">${tutMsg('s2_desc_need')}</p>
            </div>
            <div class="tut-visual-box">
                <div class="tut-vb-hero">
                    <div class="tut-vb-orb need ${isBusy || isWaiting ? 'polling' : ''}">${tutSvg(TUT_ICONS.cable, 28)}</div>
                    <div class="tut-steps-list">
                        <div>${tutMsg('s2_step_1')}</div>
                        <div>${tutMsg('s2_step_2')}</div>
                        <div>${tutMsg('s2_step_3')}</div>
                    </div>
                </div>
            </div>
            ${statusHtml}
            <div class="tut-action-row">
                <button type="button" class="action-btn glow-btn" id="tut-vb-install-btn" ${isBusy ? 'disabled' : ''}>
                    ${tutSvg(TUT_ICONS.download, 15)}<span>${mainBtnLabel}</span>
                </button>
                <button type="button" class="action-btn secondary small" id="tut-vb-recheck-btn">
                    ${tutSvg(TUT_ICONS.refresh, 14)}<span>${tutMsg('s2_recheck_btn')}</span>
                </button>
                <button type="button" class="action-btn secondary small" id="tut-vb-web-btn">
                    ${tutSvg(TUT_ICONS.external, 14)}<span>${tutMsg('s2_web_btn')}</span>
                </button>
            </div>
        `;
    }

    if (stepIdx === 2) {
        const drvOpts = tutBuildOptionsHtml(document.getElementById('driver-select'));
        const inOpts = tutBuildOptionsHtml(document.getElementById('input-select'));
        const outOpts = tutBuildOptionsHtml(document.getElementById('output-select'));
        const targetMic = getTutorialTargetOutputMic();
        const hazard = isTutorialLoopHazard();
        return `
            <div class="tut-header-block">
                <span class="tut-kicker">${tutMsg('s3_badge')}</span>
                <h2 class="tut-title">${tutMsg('s3_title')}</h2>
                <p class="tut-desc">${tutMsg('s3_desc')}</p>
            </div>
            <div class="tut-visual-box">
                <div class="tut-form-stack">
                    <div class="tut-field">
                        <label class="tut-field-label" for="tut-driver-select">${tutSvg(TUT_ICONS.sliders, 14)}<span>${tutMsg('s3_driver_label')}</span></label>
                        <div class="select-wrapper tut-select-wrap">
                            <select id="tut-driver-select" class="tut-select">${drvOpts}</select>
                        </div>
                    </div>
                    <div class="tut-form-row">
                        <div class="tut-field">
                            <label class="tut-field-label" for="tut-input-select">${tutSvg(TUT_ICONS.mic, 14)}<span>${tutMsg('s3_in_label')}</span></label>
                            <div class="select-wrapper tut-select-wrap">
                                <select id="tut-input-select" class="tut-select">${inOpts}</select>
                            </div>
                            <span class="tut-field-hint">${tutMsg('s3_in_desc')}</span>
                        </div>
                        <div class="tut-field">
                            <label class="tut-field-label" for="tut-output-select">${tutSvg(TUT_ICONS.cable, 14)}<span>${tutMsg('s3_out_label')}</span></label>
                            <div class="select-wrapper tut-select-wrap">
                                <select id="tut-output-select" class="tut-select">${outOpts}</select>
                            </div>
                            <span class="tut-field-hint">${tutMsg('s3_out_desc')}</span>
                        </div>
                    </div>
                    <div class="tut-live-target-bar">
                        <div class="tut-live-target-info">
                            <span class="tut-live-target-label">${tutMsg('s3_live_target_label')}</span>
                            <code class="tut-device-pill compact" id="tut-s3-target-name">${tutEscapeHtml(targetMic)}</code>
                        </div>
                        <button type="button" class="action-btn secondary small" id="tut-s3-test-btn">
                            ${tutSvg(TUT_ICONS.speaker, 14)}<span>${tutMsg('s3_test_btn')}</span>
                        </button>
                    </div>
                </div>
            </div>
            <div class="tut-alert-strip ${hazard ? 'active-hazard' : ''}" id="tut-s3-loop-strip">
                ${tutSvg(TUT_ICONS.alert, 18)}
                <span id="tut-s3-loop-text">${hazard ? tutMsg('s3_loop_detected') : tutMsg('s3_warn_text')}</span>
            </div>
        `;
    }

    if (stepIdx === 3) {
        const monChk = document.getElementById('monitor-toggle-checkbox');
        const monSlider = document.getElementById('monitor-volume-slider');
        const monChecked = monChk && monChk.checked ? 'checked' : '';
        const monVol = monSlider ? monSlider.value : '80';
        const monOpts = tutBuildOptionsHtml(document.getElementById('monitor-device-select'));
        return `
            <div class="tut-header-block">
                <span class="tut-kicker">${tutMsg('s4_badge')}</span>
                <h2 class="tut-title">${tutMsg('s4_title')}</h2>
                <p class="tut-desc">${tutMsg('s4_desc')}</p>
            </div>
            <div class="tut-visual-box">
                <div class="tut-form-stack">
                    <div class="tut-switch-row">
                        <div class="tut-mini-card-head">${tutSvg(TUT_ICONS.headphones, 16)}<span>${tutMsg('s4_toggle_label')}</span></div>
                        <label class="switch">
                            <input type="checkbox" id="tut-monitor-toggle" ${monChecked}>
                            <span class="slider round"></span>
                        </label>
                    </div>
                    <div class="tut-field">
                        <label class="tut-field-label" for="tut-monitor-select">${tutSvg(TUT_ICONS.speaker, 14)}<span>${tutMsg('s4_device_label')}</span></label>
                        <div class="select-wrapper tut-select-wrap">
                            <select id="tut-monitor-select" class="tut-select">${monOpts}</select>
                        </div>
                    </div>
                    <div class="tut-slider-block">
                        <div class="tut-slider-head">
                            <span class="tut-field-label">${tutMsg('s4_vol_label')}</span>
                            <span class="tut-vol-badge" id="tut-monitor-vol-val">${tutEscapeHtml(monVol)}%</span>
                        </div>
                        <input type="range" id="tut-monitor-slider" class="tut-range" min="0" max="150" value="${tutEscapeHtml(monVol)}">
                    </div>
                </div>
            </div>
            <div class="tut-note-strip">
                ${tutSvg(TUT_ICONS.shield, 18)}
                <span>${tutMsg('s4_note')}</span>
            </div>
        `;
    }

    if (stepIdx === 4) {
        const eq = '<div class="tut-eq" aria-hidden="true"><span></span><span></span><span></span></div>';
        return `
            <div class="tut-header-block">
                <span class="tut-kicker">${tutMsg('s5_badge')}</span>
                <h2 class="tut-title">${tutMsg('s5_title')}</h2>
                <p class="tut-desc">${tutMsg('s5_desc')}</p>
            </div>
            <div class="tut-visual-box">
                <div class="tut-mix-cards">
                    <div class="tut-mix-item"><div class="tut-mix-left">${tutSvg(TUT_ICONS.sliders, 15)}<span>Spotify</span></div>${eq}</div>
                    <div class="tut-mix-item"><div class="tut-mix-left">${tutSvg(TUT_ICONS.speaker, 15)}<span>Chrome</span></div>${eq}</div>
                    <div class="tut-mix-item"><div class="tut-mix-left">${tutSvg(TUT_ICONS.grid, 15)}<span>Game</span></div>${eq}</div>
                </div>
            </div>
            <div class="tut-cards-grid">
                <div class="tut-mini-card">
                    <div class="tut-mini-card-head">${tutSvg(TUT_ICONS.sliders, 16)}<span>${tutMsg('s5_p1_title')}</span></div>
                    <p>${tutMsg('s5_p1_desc')}</p>
                </div>
                <div class="tut-mini-card">
                    <div class="tut-mini-card-head">${tutSvg(TUT_ICONS.speaker, 16)}<span>${tutMsg('s5_p2_title')}</span></div>
                    <p>${tutMsg('s5_p2_desc')}</p>
                </div>
            </div>
        `;
    }

    const targetMic = getTutorialTargetOutputMic();
    const runningNow = typeof isRunning !== 'undefined' && Boolean(isRunning);
    const finalDescHtml = tutMsg('s6_final_mic_desc', {
        device: `<strong>${tutEscapeHtml(targetMic)}</strong>`
    });
    return `
        <div class="tut-header-block">
            <span class="tut-kicker">${tutMsg('s6_badge')}</span>
            <h2 class="tut-title">${tutMsg('s6_title')}</h2>
            <p class="tut-desc">${tutMsg('s6_desc')}</p>
        </div>
        <div class="tut-final-mic-callout">
            <div class="tut-final-mic-head">${tutSvg(TUT_ICONS.mic, 17)}<span>${tutMsg('s6_final_mic_title')}</span></div>
            <div class="tut-device-pill-row">
                <code class="tut-device-pill" id="tut-final-device-name">${tutEscapeHtml(targetMic)}</code>
                <button type="button" class="action-btn secondary small" id="tut-copy-mic-btn">
                    ${tutSvg(TUT_ICONS.copy, 14)}<span>${tutMsg('s6_copy_btn')}</span>
                </button>
            </div>
            <p class="tut-final-mic-desc" id="tut-final-mic-desc">${finalDescHtml}</p>
        </div>
        <div class="tut-cards-grid compact">
            <div class="tut-mini-card">
                <div class="tut-mini-card-head">${tutSvg(TUT_ICONS.folder, 15)}<span>${tutMsg('s6_p1_title')}</span></div>
                <p>${tutMsg('s6_p1_desc')}</p>
            </div>
            <div class="tut-mini-card">
                <div class="tut-mini-card-head">${tutSvg(TUT_ICONS.grid, 15)}<span>${tutMsg('s6_p2_title')}</span></div>
                <p>${tutMsg('s6_p2_desc')}</p>
            </div>
            <div class="tut-mini-card">
                <div class="tut-mini-card-head">${tutSvg(TUT_ICONS.speaker, 15)}<span>${tutMsg('s6_p3_title')}</span></div>
                <p>${tutMsg('s6_p3_desc')}</p>
            </div>
        </div>
        <div class="tut-try-row">
            <button type="button" class="action-btn secondary small" id="tut-s6-test-btn">
                ${tutSvg(TUT_ICONS.speaker, 14)}<span>${tutMsg('s3_test_btn')}</span>
            </button>
            <button type="button" class="action-btn primary small ${runningNow ? 'running' : ''}" id="tut-s6-route-btn">
                ${tutSvg(TUT_ICONS.play, 14)}<span>${runningNow ? tutMsg('s6_try_route_stop') : tutMsg('s6_try_route_start')}</span>
            </button>
        </div>
    `;
}

function renderTutorialStep(direction = 'next') {
    if (typeof closeActiveCustomSelect === 'function') closeActiveCustomSelect(false);
    const overlay = document.getElementById('tutorial-overlay');
    if (!overlay) return;
    tutDirection = direction;

    const dots = Array.from({ length: TUT_TOTAL_STEPS }, (_, idx) => {
        const cls = idx === tutCurrentStep ? 'active' : (idx < tutCurrentStep ? 'done' : '');
        return `<button type="button" class="tut-dot ${cls}" data-tut-step="${idx}" aria-label="${tutMsg('step_of', { cur: idx + 1, total: TUT_TOTAL_STEPS })}"></button>`;
    }).join('');

    const isLast = tutCurrentStep === TUT_TOTAL_STEPS - 1;
    const isVbStep = tutCurrentStep === 1;
    const vbNeedsSkip = isVbStep && !tutVbInstalled;

    const animClass = direction === 'prev' ? 'anim-prev' : (direction === 'next' ? 'anim-next' : '');
    const primaryLabel = isLast ? tutMsg('finish') : (vbNeedsSkip ? tutMsg('s2_skip_hint') : tutMsg('next'));
    const primaryClass = vbNeedsSkip ? 'action-btn secondary small' : 'action-btn primary';

    overlay.innerHTML = `
        <div class="tutorial-card" role="dialog" aria-modal="true">
            <div class="tut-topbar">
                <div class="tut-progress-wrap">
                    <span class="tut-step-counter">${tutMsg('step_of', { cur: tutCurrentStep + 1, total: TUT_TOTAL_STEPS })}</span>
                    <div class="tut-dots">${dots}</div>
                </div>
                <button type="button" class="tut-close-x" id="tut-close-btn" title="${tutMsg('close')}">✕</button>
            </div>
            <div class="tut-body">
                <div class="tut-step-stage ${animClass}">
                    ${buildStepHtml(tutCurrentStep)}
                </div>
            </div>
            <div class="tut-footer">
                <button type="button" class="tut-skip-btn" id="tut-skip-btn">${tutMsg('skip')}</button>
                <div class="tut-footer-actions">
                    ${tutCurrentStep > 0 ? `<button type="button" class="action-btn secondary small" id="tut-back-btn">${tutMsg('back')}</button>` : ''}
                    <button type="button" class="${primaryClass}" id="tut-next-btn">${primaryLabel}</button>
                </div>
            </div>
        </div>
    `;

    // Bind events
    overlay.querySelectorAll('[data-tut-lang]').forEach((btn) => {
        btn.addEventListener('click', () => {
            if (typeof applyLanguage === 'function') applyLanguage(btn.dataset.tutLang, true);
        });
    });
    overlay.querySelectorAll('[data-tut-step]').forEach((dot) => {
        dot.addEventListener('click', () => {
            const target = parseInt(dot.dataset.tutStep, 10);
            if (!isNaN(target) && target !== tutCurrentStep) {
                const dir = target > tutCurrentStep ? 'next' : 'prev';
                tutCurrentStep = target;
                if (tutCurrentStep === 1 && !tutVbInstalled) startVbPolling();
                else stopVbPolling();
                renderTutorialStep(dir);
            }
        });
    });

    const closeBtn = document.getElementById('tut-close-btn');
    const skipBtn = document.getElementById('tut-skip-btn');
    const backBtn = document.getElementById('tut-back-btn');
    const nextBtn = document.getElementById('tut-next-btn');

    if (closeBtn) closeBtn.addEventListener('click', () => closeTutorial(true));
    if (skipBtn) skipBtn.addEventListener('click', () => closeTutorial(true));
    if (backBtn) backBtn.addEventListener('click', () => {
        tutCurrentStep = Math.max(0, tutCurrentStep - 1);
        if (tutCurrentStep === 1 && !tutVbInstalled) startVbPolling();
        else stopVbPolling();
        renderTutorialStep('prev');
    });
    if (nextBtn) nextBtn.addEventListener('click', () => {
        if (tutCurrentStep >= TUT_TOTAL_STEPS - 1) {
            closeTutorial(true);
            return;
        }
        tutCurrentStep += 1;
        if (tutCurrentStep === 1 && !tutVbInstalled) startVbPolling();
        else stopVbPolling();
        renderTutorialStep('next');
    });

    const vbInstallBtn = document.getElementById('tut-vb-install-btn');
    const vbRecheckBtn = document.getElementById('tut-vb-recheck-btn');
    const vbWebBtn = document.getElementById('tut-vb-web-btn');
    if (vbInstallBtn) vbInstallBtn.addEventListener('click', startVBCableInstall);
    if (vbRecheckBtn) vbRecheckBtn.addEventListener('click', () => pollVBCableStatus(true));
    if (vbWebBtn) vbWebBtn.addEventListener('click', () => {
        if (typeof openVBCableSite === 'function') openVBCableSite();
    });

    // Step 3 interactive audio routing bindings
    const tutDrvSel = document.getElementById('tut-driver-select');
    const tutInSel = document.getElementById('tut-input-select');
    const tutOutSel = document.getElementById('tut-output-select');
    const tutS3TestBtn = document.getElementById('tut-s3-test-btn');
    if (tutDrvSel) {
        tutDrvSel.addEventListener('change', (e) => {
            const drvSel = document.getElementById('driver-select');
            if (drvSel) {
                drvSel.value = e.target.value;
                if (typeof updateDevices === 'function') {
                    updateDevices(parseInt(e.target.value, 10));
                }
                if (tutInSel) tutInSel.innerHTML = tutBuildOptionsHtml(document.getElementById('input-select'));
                if (tutOutSel) tutOutSel.innerHTML = tutBuildOptionsHtml(document.getElementById('output-select'));
                if (typeof refreshAllCustomSelects === 'function') refreshAllCustomSelects(overlay);
                syncTutorialLiveControls();
                if (typeof scheduleLiveApplyIfRunning === 'function') scheduleLiveApplyIfRunning();
            }
        });
    }
    if (tutInSel) {
        tutInSel.addEventListener('change', (e) => {
            const inSel = document.getElementById('input-select');
            if (inSel) {
                inSel.value = e.target.value;
                if (typeof updateRoutingGuide === 'function') updateRoutingGuide(true);
                syncTutorialLiveControls();
                if (typeof scheduleLiveApplyIfRunning === 'function') scheduleLiveApplyIfRunning();
            }
        });
    }
    if (tutOutSel) {
        tutOutSel.addEventListener('change', (e) => {
            const outSel = document.getElementById('output-select');
            if (outSel) {
                outSel.value = e.target.value;
                if (typeof updateRoutingGuide === 'function') updateRoutingGuide(true);
                syncTutorialLiveControls();
                if (typeof scheduleLiveApplyIfRunning === 'function') scheduleLiveApplyIfRunning();
            }
        });
    }
    if (tutS3TestBtn) {
        tutS3TestBtn.addEventListener('click', () => {
            if (typeof playTestChime === 'function') playTestChime();
        });
    }

    // Step 4 interactive headphone monitoring bindings
    const tutMonToggle = document.getElementById('tut-monitor-toggle');
    const tutMonSel = document.getElementById('tut-monitor-select');
    const tutMonSlider = document.getElementById('tut-monitor-slider');
    const tutMonVolVal = document.getElementById('tut-monitor-vol-val');
    if (tutMonToggle) {
        tutMonToggle.addEventListener('change', (e) => {
            const monChk = document.getElementById('monitor-toggle-checkbox');
            if (monChk) {
                monChk.checked = e.target.checked;
                monChk.dispatchEvent(new Event('change'));
                if (typeof saveCurrentConfigDebounced === 'function') saveCurrentConfigDebounced();
            }
        });
    }
    if (tutMonSel) {
        tutMonSel.addEventListener('change', (e) => {
            const monSel = document.getElementById('monitor-device-select');
            if (monSel) {
                monSel.value = e.target.value;
                monSel.dispatchEvent(new Event('change'));
                if (typeof updateRoutingGuide === 'function') updateRoutingGuide(true);
            }
        });
    }
    if (tutMonSlider) {
        tutMonSlider.addEventListener('input', (e) => {
            const val = e.target.value;
            if (tutMonVolVal) tutMonVolVal.textContent = `${val}%`;
            const monSlider = document.getElementById('monitor-volume-slider');
            if (monSlider) {
                monSlider.value = val;
                monSlider.dispatchEvent(new Event('input'));
                if (typeof saveCurrentConfigDebounced === 'function') saveCurrentConfigDebounced();
            }
        });
    }

    // Step 6 interactive callout + test/route bindings
    const tutCopyBtn = document.getElementById('tut-copy-mic-btn');
    const tutS6TestBtn = document.getElementById('tut-s6-test-btn');
    const tutS6RouteBtn = document.getElementById('tut-s6-route-btn');
    if (tutCopyBtn) {
        tutCopyBtn.addEventListener('click', () => {
            if (typeof copyDiscordMicName === 'function') copyDiscordMicName();
        });
    }
    if (tutS6TestBtn) {
        tutS6TestBtn.addEventListener('click', () => {
            if (typeof playTestChime === 'function') playTestChime();
        });
    }
    if (tutS6RouteBtn) {
        tutS6RouteBtn.addEventListener('click', () => {
            const mainToggle = document.getElementById('toggle-btn');
            if (mainToggle) mainToggle.click();
        });
    }

    if (typeof enhanceAllCustomSelects === 'function') {
        enhanceAllCustomSelects(overlay);
    }
}

function updateTutorialTranslations() {
    const helpBtn = document.getElementById('open-tutorial-btn');
    if (helpBtn) helpBtn.title = tutMsg('guide_btn_title');
    if (tutIsOpen) renderTutorialStep('none');
}

function openTutorial(startStep = 0) {
    const overlay = document.getElementById('tutorial-overlay');
    if (!overlay) return;
    syncVbStateFromAudioData();
    tutCurrentStep = Math.max(0, Math.min(TUT_TOTAL_STEPS - 1, startStep));
    tutIsOpen = true;
    overlay.classList.add('open');
    overlay.setAttribute('aria-hidden', 'false');
    if (tutCurrentStep === 1 && !tutVbInstalled) startVbPolling();
    else stopVbPolling();
    renderTutorialStep('next');
}

function closeTutorial(markDone = true) {
    if (typeof closeActiveCustomSelect === 'function') closeActiveCustomSelect(false);
    stopVbPolling();
    tutIsOpen = false;
    const overlay = document.getElementById('tutorial-overlay');
    if (overlay) {
        overlay.classList.remove('open');
        overlay.setAttribute('aria-hidden', 'true');
        overlay.innerHTML = '';
    }
    if (markDone) {
        try { localStorage.setItem('soundx_tutorial_completed', '1'); } catch (e) { }
        fetch('/api/config/save', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ tutorial_completed: true })
        }).catch(() => { });
    }
}

function maybeAutoOpenTutorial(initData) {
    const helpBtn = document.getElementById('open-tutorial-btn');
    if (helpBtn) {
        helpBtn.title = tutMsg('guide_btn_title');
        if (!helpBtn.dataset.bound) {
            helpBtn.dataset.bound = '1';
            helpBtn.addEventListener('click', () => openTutorial(0));
        }
    }

    const forceParam = location.search.indexOf('tutorial=1') > -1;
    const hasServerFlag = Boolean(initData && initData.config && typeof initData.config.tutorial_completed === 'boolean');
    let tutorialDone = false;

    if (hasServerFlag) {
        tutorialDone = Boolean(initData.config.tutorial_completed);
        try {
            if (tutorialDone) {
                localStorage.setItem('soundx_tutorial_completed', '1');
            } else {
                localStorage.removeItem('soundx_tutorial_completed');
            }
        } catch (e) { }
    } else {
        try { tutorialDone = localStorage.getItem('soundx_tutorial_completed') === '1'; } catch (e) { }
    }

    if (forceParam || !tutorialDone) {
        openTutorial(0);
    }
}
