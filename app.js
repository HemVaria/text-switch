// Typi AI & Grammarly Engine for Web & Desktop Studio

// Default Command Library
const DEFAULT_COMMANDS = {
    '@fix': {
        name: '@fix',
        desc: 'Grammar, typo, and spelling correction',
        prompt: 'Fix all grammar, spelling, punctuation, and typographical errors in the following text. Preserve the original meaning and formatting. Output ONLY the corrected text without explanations.',
        type: 'system'
    },
    '@improve': {
        name: '@improve',
        desc: 'Improve writing quality and vocabulary',
        prompt: 'Improve the writing quality, vocabulary, and sentence structure of the following text while keeping it concise and natural. Output ONLY the improved text.',
        type: 'system'
    },
    '@polite': {
        name: '@polite',
        desc: 'Make text professional and courteous',
        prompt: 'Rewrite the following text to sound polite, professional, and respectful. Output ONLY the rewritten text.',
        type: 'system'
    },
    '@casual': {
        name: '@casual',
        desc: 'Make text friendly and conversational',
        prompt: 'Rewrite the following text in a warm, friendly, casual tone. Output ONLY the rewritten text.',
        type: 'system'
    },
    '@rephrase': {
        name: '@rephrase',
        desc: 'Rewrite sentence with alternate phrasing',
        prompt: 'Rephrase the following text to convey the exact same idea using different words. Output ONLY the rephrased text.',
        type: 'system'
    },
    '@summ': {
        name: '@summ',
        desc: 'Summarize text into key points',
        prompt: 'Summarize the following text concisely. Output ONLY the summary.',
        type: 'system'
    },
    '@expand': {
        name: '@expand',
        desc: 'Expand and add detail to text',
        prompt: 'Expand the following draft with helpful context, details, and clarity. Output ONLY the expanded text.',
        type: 'system'
    },
    '@bullet': {
        name: '@bullet',
        desc: 'Convert text into bullet points',
        prompt: 'Convert the main points of the following text into clear bullet points. Output ONLY the bullet list.',
        type: 'system'
    },
    '@translate': {
        name: '@translate',
        desc: 'Translate text to English/target language',
        prompt: 'Translate the following text into clear, natural English (or the primary target language). Output ONLY the translation.',
        type: 'system'
    },
    '@emoji': {
        name: '@emoji',
        desc: 'Add relevant expressive emojis',
        prompt: 'Add appropriate, expressive emojis throughout the text to make it lively. Output ONLY the enhanced text.',
        type: 'system'
    },
    '@typi': {
        name: '@typi',
        desc: 'General AI writing assistant',
        prompt: 'Act as an expert writing assistant. Fulfill the user prompt or complete the text request professionally. Output ONLY the final result.',
        type: 'system'
    },
    '@pro': {
        name: '@pro',
        desc: 'Authoritative & Concise Business Tone',
        prompt: 'Rewrite this text to sound professional, concise, authoritative, and suitable for senior stakeholders.',
        type: 'custom'
    }
};

// Application State
const state = {
    apiKey: localStorage.getItem('typi_gemini_api_key') || '',
    model: localStorage.getItem('typi_gemini_model') || 'gemini-1.5-flash',
    offlineFallback: localStorage.getItem('typi_offline_fallback') !== 'false',
    commands: JSON.parse(localStorage.getItem('typi_custom_commands')) || DEFAULT_COMMANDS,
    history: JSON.parse(localStorage.getItem('typi_history')) || [],
    activeTab: 'studio',
    transformCount: parseInt(localStorage.getItem('typi_transform_count') || '0')
};

// Initialize Application
document.addEventListener('DOMContentLoaded', () => {
    initNavigation();
    initEditor();
    initSettings();
    initCommandLibrary();
    initGrammarlyInspector();
    initHistory();
    updateApiStatusWidget();
    updateTransformCount();
});

// --- NAVIGATION & TABS ---
function initNavigation() {
    const navItems = document.querySelectorAll('.nav-item');
    const tabPanes = document.querySelectorAll('.tab-pane');
    
    navItems.forEach(item => {
        item.addEventListener('click', () => {
            const targetTab = item.getAttribute('data-tab');
            
            navItems.forEach(n => n.classList.remove('active'));
            item.classList.add('active');
            
            tabPanes.forEach(pane => {
                if (pane.id === `pane-${targetTab}`) {
                    pane.classList.remove('hidden');
                } else {
                    pane.classList.add('hidden');
                }
            });
            
            state.activeTab = targetTab;
            updateHeaderTitle(targetTab);
        });
    });

    document.getElementById('btn-quick-key')?.addEventListener('click', () => {
        document.querySelector('.nav-item[data-tab="settings"]').click();
    });
}

function updateHeaderTitle(tab) {
    const titles = {
        'studio': { title: 'Live Typi AI Studio', sub: 'Type text with `@command` triggers to automatically transform text using Gemini AI.' },
        'grammarly': { title: 'Grammarly AI Inspector', sub: 'Deep proofreading, spell check, and tone analysis powered by Gemini.' },
        'commands': { title: 'Command Library (`@shortcuts`)', sub: 'Manage built-in shortcuts and build custom AI prompt commands.' },
        'history': { title: 'Transformation History', sub: 'Review, search, and copy past AI transformations.' },
        'settings': { title: 'Gemini API & Settings', sub: 'Set up your free Google Gemini API key and configure AI execution.' },
        'desktop': { title: 'Windows Desktop App', sub: 'Run Typi AI system-wide across WhatsApp, Slack, Gmail, Notepad, and Chrome.' }
    };
    
    if (titles[tab]) {
        document.getElementById('page-title').innerText = titles[tab].title;
        document.getElementById('page-subtitle').innerText = titles[tab].sub;
    }
}

// --- LIVE EDITOR & @ COMMAND DETECTOR ---
function initEditor() {
    const textarea = document.getElementById('main-editor');
    const tooltip = document.getElementById('floating-tooltip');
    const tooltipCmd = document.getElementById('tooltip-command');
    const tooltipPreview = document.getElementById('tooltip-preview');
    let debounceTimer;

    textarea.addEventListener('input', () => {
        const text = textarea.value;
        runRealtimeGrammarCheck(text);
        
        clearTimeout(debounceTimer);
        debounceTimer = setTimeout(() => {
            detectAndProcessCommand(text);
        }, 600);
    });

    // Preset Chip Click
    document.querySelectorAll('.chip-btn').forEach(btn => {
        btn.addEventListener('click', () => {
            const sampleText = btn.getAttribute('data-sample');
            textarea.value = sampleText;
            textarea.focus();
            runRealtimeGrammarCheck(sampleText);
            detectAndProcessCommand(sampleText, true);
        });
    });

    // Manual Transform Trigger
    document.getElementById('btn-trigger-ai').addEventListener('click', () => {
        detectAndProcessCommand(textarea.value, true);
    });

    // Clear Button
    document.getElementById('btn-clear-editor').addEventListener('click', () => {
        textarea.value = '';
        tooltip.classList.add('hidden');
        runRealtimeGrammarCheck('');
    });
}

// Command Parser & Transformer
async function detectAndProcessCommand(fullText, forceExecution = false) {
    if (!fullText || !fullText.trim()) return;

    // Search for @command syntax anywhere in text (e.g. "i completed task @fix")
    const words = fullText.trim().split(/\s+/);
    const lastWord = words[words.length - 1];
    
    let targetCommand = null;
    let targetText = '';

    if (lastWord && lastWord.startsWith('@')) {
        const cmdKey = lastWord.toLowerCase();
        if (state.commands[cmdKey]) {
            targetCommand = state.commands[cmdKey];
            targetText = words.slice(0, words.length - 1).join(' ');
        }
    }

    if (!targetCommand && forceExecution) {
        // Default to @typi if manual button clicked without explicit @
        targetCommand = state.commands['@typi'];
        targetText = fullText;
    }

    if (targetCommand && targetText) {
        showTooltip(targetCommand.name, `Running ${targetCommand.desc}...`);
        
        try {
            const result = await executeAiTransformation(targetText, targetCommand);
            
            // Inline Replace Text in Editor
            const textarea = document.getElementById('main-editor');
            textarea.value = result;
            
            showTooltip(targetCommand.name, `✨ Replaced with AI result!`);
            setTimeout(() => hideTooltip(), 2500);

            // Save to History
            addHistoryItem(targetCommand.name, targetText, result);
            runRealtimeGrammarCheck(result);

            state.transformCount++;
            updateTransformCount();
        } catch (err) {
            showTooltip(targetCommand.name, `Error: ${err.message}`);
        }
    }
}

function showTooltip(cmdName, previewMessage) {
    const tooltip = document.getElementById('floating-tooltip');
    document.getElementById('tooltip-command').innerText = cmdName;
    document.getElementById('tooltip-preview').innerText = previewMessage;
    tooltip.classList.remove('hidden');
}

function hideTooltip() {
    document.getElementById('floating-tooltip').classList.add('hidden');
}

// --- GEMINI API & OFFLINE TRANSFORM ENGINE ---
async function executeAiTransformation(inputText, commandObj) {
    // 1. Check if Gemini API key is provided
    if (state.apiKey && state.apiKey.trim()) {
        return await callGeminiApi(inputText, commandObj);
    }
    
    // 2. If Offline Fallback Enabled, use Smart Rule-based Transformer
    if (state.offlineFallback) {
        return executeOfflineFallback(inputText, commandObj);
    }

    throw new Error('Gemini API Key missing! Please enter your free key in Settings.');
}

async function callGeminiApi(inputText, commandObj) {
    const endpoint = `https://generativelanguage.googleapis.com/v1beta/models/${state.model}:generateContent?key=${state.apiKey.trim()}`;

    const promptText = `${commandObj.prompt}\n\nInput Text:\n"${inputText}"`;

    const requestBody = {
        contents: [
            {
                parts: [
                    { text: promptText }
                ]
            }
        ],
        generationConfig: {
            temperature: 0.3,
            maxOutputTokens: 1024
        }
    };

    const response = await fetch(endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(requestBody)
    });

    if (!response.ok) {
        const errorData = await response.json().catch(() => ({}));
        throw new Error(errorData.error?.message || `Gemini API returned status ${response.status}`);
    }

    const data = await response.json();
    const candidate = data.candidates?.[0]?.content?.parts?.[0]?.text;

    if (!candidate) {
        throw new Error('Received empty response from Gemini AI.');
    }

    return candidate.trim();
}

// Smart Offline Heuristics (Works even without internet/API key)
function executeOfflineFallback(text, commandObj) {
    const cmd = commandObj.name;
    let result = text;

    if (cmd === '@fix') {
        result = result
            .replace(/\bi has\b/gi, 'I have')
            .replace(/\bi is\b/gi, 'I am')
            .replace(/\bteh\b/gi, 'the')
            .replace(/\bwaht\b/gi, 'what')
            .replace(/\bdont\b/gi, "don't")
            .replace(/\bcant\b/gi, "can't")
            .replace(/\bIm\b/gi, "I'm")
            .replace(/\basap\b/gi, 'as soon as possible');
        result = result.charAt(0).toUpperCase() + result.slice(1);
        if (!/[.!?]$/.test(result)) result += '.';
    } else if (cmd === '@polite') {
        result = `Dear recipient,\n\nI am writing regarding the following: ${text.trim()}.\n\nThank you for your assistance.\nBest regards,`;
    } else if (cmd === '@casual') {
        result = `Hey! Just wanted to share: ${text.toLowerCase().trim()} 😊`;
    } else if (cmd === '@summ') {
        result = `Summary: ${text.split('.').slice(0, 2).join('. ')}.`;
    } else if (cmd === '@bullet') {
        const lines = text.split(/,|\./).filter(s => s.trim());
        result = lines.map(line => `• ${line.trim()}`).join('\n');
    } else if (cmd === '@emoji') {
        result = `${text} 🚀✨ Write faster with Typi AI! 💡`;
    } else {
        // Generic fallback rewrite
        result = text.charAt(0).toUpperCase() + text.slice(1);
        if (!/[.!?]$/.test(result)) result += '.';
    }

    return result;
}

// --- REAL-TIME GRAMMARLY INSPECTOR ---
function runRealtimeGrammarCheck(text) {
    const listEl = document.getElementById('suggestions-list');
    if (!listEl) return;

    if (!text || !text.trim()) {
        listEl.innerHTML = `
            <div class="empty-suggestions">
                <i class="fa-solid fa-circle-check text-emerald"></i>
                <p>No grammar or spelling errors detected in current text.</p>
            </div>`;
        updateToneMeters(0, 0, 0, 100);
        return;
    }

    const suggestions = [];

    // Simple Grammar & Typo Heuristic Detector
    const checks = [
        { pattern: /\bi has\b/gi, original: 'i has', replace: 'I have', msg: 'Subject-verb agreement error' },
        { pattern: /\bi is\b/gi, original: 'i is', replace: 'I am', msg: 'Subject-verb agreement error' },
        { pattern: /\bteh\b/gi, original: 'teh', replace: 'the', msg: 'Typographical spelling error' },
        { pattern: /\bdont\b/gi, original: 'dont', replace: "don't", msg: 'Missing apostrophe' },
        { pattern: /\bcant\b/gi, original: 'cant', replace: "can't", msg: 'Missing apostrophe' },
        { pattern: /\bIm\b/gi, original: 'Im', replace: "I'm", msg: 'Missing apostrophe' },
        { pattern: /\basap\b/gi, original: 'asap', replace: 'as soon as possible', msg: 'Informal abbreviation' }
    ];

    checks.forEach(check => {
        if (check.pattern.test(text)) {
            suggestions.push(check);
        }
    });

    if (suggestions.length === 0) {
        listEl.innerHTML = `
            <div class="empty-suggestions">
                <i class="fa-solid fa-circle-check text-emerald"></i>
                <p>Your text looks clean, accurate, and ready!</p>
            </div>`;
        updateToneMeters(75, 95, 90, 98);
    } else {
        listEl.innerHTML = suggestions.map(s => `
            <div class="suggestion-item grammar">
                <span>${s.msg}</span>
                <div>
                    <span class="suggestion-original">${s.original}</span> → 
                    <span class="suggestion-replacement">${s.replace}</span>
                </div>
            </div>
        `).join('');

        const score = Math.max(60, 100 - (suggestions.length * 10));
        updateToneMeters(50, 70, 60, score);
    }
}

function updateToneMeters(formality, clarity, confidence, overallScore) {
    const fBar = document.getElementById('meter-formality');
    const cBar = document.getElementById('meter-clarity');
    const confBar = document.getElementById('meter-confidence');
    const scoreEl = document.getElementById('overall-score');

    if (fBar) fBar.style.width = `${formality}%`;
    if (cBar) cBar.style.width = `${clarity}%`;
    if (confBar) confBar.style.width = `${confidence}%`;
    if (scoreEl) scoreEl.innerText = `${overallScore} Score`;
}

// Deep Proofread Tab Handler
function initGrammarlyInspector() {
    const btn = document.getElementById('btn-run-grammarly');
    const input = document.getElementById('grammarly-input');
    const output = document.getElementById('grammarly-result');

    btn?.addEventListener('click', async () => {
        const text = input.value;
        if (!text || !text.trim()) return;

        output.innerHTML = `<p class="placeholder-text"><i class="fa-solid fa-spinner fa-spin"></i> Gemini is analyzing spelling, grammar, tone, and conciseness...</p>`;

        try {
            const proofreadCmd = {
                prompt: 'Act as a professional editor and Grammarly proofreader. Correct all spelling, grammar, and punctuation mistakes in the text. Improve sentence flow and tone. Provide the complete corrected text followed by a brief summary of key improvements.'
            };
            const result = await executeAiTransformation(text, proofreadCmd);
            output.innerHTML = `<div style="white-space: pre-wrap;">${result}</div>`;
        } catch (err) {
            output.innerHTML = `<p style="color: var(--accent-rose);">Error during proofreading: ${err.message}</p>`;
        }
    });
}

// --- COMMAND LIBRARY MANAGER ---
function initCommandLibrary() {
    renderCommandGrid();

    // Custom Command Modal
    const modal = document.getElementById('custom-cmd-modal');
    document.getElementById('btn-add-custom-cmd')?.addEventListener('click', () => {
        modal.classList.remove('hidden');
    });

    document.getElementById('btn-close-modal')?.addEventListener('click', () => modal.classList.add('hidden'));
    document.getElementById('btn-cancel-modal')?.addEventListener('click', () => modal.classList.add('hidden'));

    document.getElementById('btn-save-custom-cmd')?.addEventListener('click', () => {
        const nameInput = document.getElementById('modal-cmd-name').value.trim();
        const descInput = document.getElementById('modal-cmd-desc').value.trim();
        const promptInput = document.getElementById('modal-cmd-prompt').value.trim();

        if (!nameInput || !promptInput) {
            alert('Please enter both command trigger name (e.g. @pro) and AI prompt.');
            return;
        }

        const cmdKey = nameInput.startsWith('@') ? nameInput.toLowerCase() : `@${nameInput.toLowerCase()}`;
        state.commands[cmdKey] = {
            name: cmdKey,
            desc: descInput || 'Custom AI command shortcut',
            prompt: promptInput,
            type: 'custom'
        };

        localStorage.setItem('typi_custom_commands', JSON.stringify(state.commands));
        renderCommandGrid();
        modal.classList.add('hidden');
        alert(`Custom command ${cmdKey} saved! You can now type it in the studio or any app.`);
    });
}

function renderCommandGrid() {
    const grid = document.getElementById('command-grid');
    if (!grid) return;

    grid.innerHTML = Object.values(state.commands).map(cmd => `
        <div class="cmd-card">
            <div class="cmd-tag">${cmd.name} ${cmd.type === 'custom' ? '<span class="badge" style="font-size: 9px;">CUSTOM ⭐</span>' : ''}</div>
            <div class="cmd-desc">${cmd.desc}</div>
            <div class="cmd-prompt">${cmd.prompt}</div>
        </div>
    `).join('');
}

// --- HISTORY LOGS ---
function initHistory() {
    renderHistoryList();

    document.getElementById('btn-clear-history')?.addEventListener('click', () => {
        state.history = [];
        localStorage.setItem('typi_history', JSON.stringify([]));
        renderHistoryList();
    });

    document.getElementById('history-search')?.addEventListener('input', (e) => {
        renderHistoryList(e.target.value);
    });
}

function addHistoryItem(cmd, input, output) {
    const item = {
        id: Date.now(),
        cmd,
        input,
        output,
        time: new Date().toLocaleTimeString()
    };
    state.history.unshift(item);
    if (state.history.length > 50) state.history.pop();
    localStorage.setItem('typi_history', JSON.stringify(state.history));
    renderHistoryList();
}

function renderHistoryList(filter = '') {
    const list = document.getElementById('history-list');
    if (!list) return;

    let items = state.history;
    if (filter) {
        items = items.filter(h => h.input.toLowerCase().includes(filter.toLowerCase()) || h.output.toLowerCase().includes(filter.toLowerCase()));
    }

    if (items.length === 0) {
        list.innerHTML = `<p class="placeholder-text" style="text-align: center; padding: 24px;">No history records found.</p>`;
        return;
    }

    list.innerHTML = items.map(h => `
        <div class="card" style="margin-bottom: 12px; padding: 14px;">
            <div style="display: flex; justify-content: space-between; margin-bottom: 8px;">
                <span class="cmd-tag" style="font-size: 13px;">${h.cmd}</span>
                <span class="help-text">${h.time}</span>
            </div>
            <div style="font-size: 13px; color: var(--text-muted); margin-bottom: 6px;">Input: <em>"${h.input}"</em></div>
            <div style="font-size: 14px; color: var(--accent-emerald); font-weight: 500;">Result: ${h.output}</div>
        </div>
    `).join('');
}

// --- SETTINGS MANAGER ---
function initSettings() {
    const apiKeyInput = document.getElementById('gemini-api-key');
    const modelSelect = document.getElementById('gemini-model-select');
    const offlineCheck = document.getElementById('toggle-offline-fallback');

    if (apiKeyInput) apiKeyInput.value = state.apiKey;
    if (modelSelect) modelSelect.value = state.model;
    if (offlineCheck) offlineCheck.checked = state.offlineFallback;

    document.getElementById('btn-save-api-key')?.addEventListener('click', () => {
        state.apiKey = apiKeyInput.value.trim();
        state.model = modelSelect.value;
        state.offlineFallback = offlineCheck.checked;

        localStorage.setItem('typi_gemini_api_key', state.apiKey);
        localStorage.setItem('typi_gemini_model', state.model);
        localStorage.setItem('typi_offline_fallback', state.offlineFallback);

        updateApiStatusWidget();
        alert('Settings saved successfully!');
    });

    document.getElementById('btn-toggle-key-visibility')?.addEventListener('click', () => {
        apiKeyInput.type = apiKeyInput.type === 'password' ? 'text' : 'password';
    });
}

function updateApiStatusWidget() {
    const dot = document.getElementById('status-dot');
    const title = document.getElementById('status-text');
    const sub = document.getElementById('status-sub');

    if (!dot) return;

    if (state.apiKey && state.apiKey.trim()) {
        dot.className = 'status-indicator success';
        title.innerText = 'Gemini Free API Active';
        sub.innerText = `Connected (${state.model})`;
    } else {
        dot.className = 'status-indicator warning';
        title.innerText = 'Offline Fallback Engine';
        sub.innerText = 'Add free API key in Settings';
    }
}

function updateTransformCount() {
    const el = document.getElementById('transform-count');
    if (el) el.innerText = state.transformCount;
    localStorage.setItem('typi_transform_count', state.transformCount.toString());
}
