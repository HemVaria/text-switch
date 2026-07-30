# TextSwitch — Project Summary, Completed Accomplishments & Product Requirements Document (PRD)

---

## 📌 Executive Summary

**TextSwitch** is a high-performance Windows desktop text expander and inline AI writing assistant built in **Rust**. It brings **Typi AI** and **Grammarly**-style real-time writing capabilities to **every single Windows application** (Notepad, Chrome, WhatsApp, Slack, VS Code, Word, etc.).

Instead of switching back and forth between ChatGPT/Gemini and your work window, you type text directly into any text input followed by an inline `@command` (e.g. `@fix`, `@improve`, `@polite`, `@typi`), press your activation key (`Right Ctrl` by default), and TextSwitch instantly replaces the text with AI-generated results.

---

## ✅ Work Completed & Accomplishments

### 1. **Core AI Engine Integration (`src/ai.rs`)**
- Integrated Google Gemini REST API (`gemini-2.5-flash`, `gemini-2.0-flash`, `gemini-1.5-flash`, etc.) using `reqwest::blocking`.
- Implemented **Multi-Model Fallback**: If a requested model fails, the engine automatically attempts fallback models sequentially.
- Implemented **Offline Heuristic Fallback Engine**: If no internet or API key is available, TextSwitch still performs smart offline rules for `@fix`, `@polite`, `@casual`, `@bullet`, `@emoji`, etc.
- Added `fetch_available_models(api_key)` to dynamically list all models enabled on your Google AI Studio account.

### 2. **Low-Level Windows Keyboard Hook & Buffer Fixes (`src/hook.rs` & `src/matcher.rs`)**
- **Shift Key Fix**: Resolved a critical issue where holding `Shift` (e.g. to type `@` via `Shift+2`) previously reset the entire keystroke buffer. Made modifier keys transparent to the buffer.
- **Full Symbol Support**: Added support for all shifted symbols (`@`, `!`, `#`, `$`, `%`, `^`, `&`, `*`, `(`, `)`, `:`, `"`, `<`, `>`, `?`, `_`, `+`).
- **Buffer Expansion**: Increased rolling key buffer capacity from 100 to **2000 characters** to support long paragraphs and complex prompts.
- **Case-Insensitive Matching**: Ensured static text triggers (e.g. `cli`, `uiux`) match reliably regardless of Shift or CapsLock status.

### 3. **Desktop GUI & Diagnostics (`src/editor.rs`)**
- Added **Gemini API Key input field** in the egui footer bar.
- Added **Model Selector Input Box** allowing users to specify custom model strings.
- Added **Test API Button**: Executes a live test request and displays the HTTP status code and log trace directly in the UI.
- Added **List Models Button**: Queries Google AI Studio's `models.list` API endpoint and displays active available models.
- Integrated **Tray Icon Support** for background execution.

### 4. **Live Web Studio Playground (`index.html`, `style.css`, `app.js`)**
- Built an interactive Web Studio with Grammarly-style grammar highlighting and Typi AI command testing right in the browser.

### 5. **Documentation & Unit Test Suite**
- 32/32 Rust unit tests passing cleanly across `config`, `editor`, `hook`, and `matcher`.
- Created comprehensive `README.md` and `walkthrough.md`.

---

## 🎯 Product Requirements Document (PRD)

### 1. Vision & Core Value Proposition
To provide the fastest, zero-friction inline AI writing assistant and text expander on Windows. Eliminates window-switching fatigue by bringing AI directly into every text box on the OS.

### 2. Functional Requirements

#### A. Static Text Expansion
- Type custom triggers (e.g. `uiux`, `authfix`, `commitmsg`) and press Activation Key to expand saved paragraphs/templates.
- Hot-reloads configuration automatically when `triggers.toml` changes.

#### B. Built-In `@commands` (Typi AI & Grammarly Parity)
| Command | Purpose / Behavior |
| --- | --- |
| `@fix` | Fixes grammar, spelling, punctuation, and typos (Grammarly mode). |
| `@improve` | Enhances writing quality, vocabulary, and flow. |
| `@polite` | Converts informal text into professional, polite business tone. |
| `@casual` | Rewrites text into a warm, friendly tone. |
| `@rephrase` | Rewrites sentences using alternative wording. |
| `@summ` | Summarizes text into concise points. |
| `@expand` | Expands bullet points or drafts with context. |
| `@bullet` | Converts paragraphs into clean bulleted lists. |
| `@translate` | Translates text to natural English or target language. |
| `@emoji` | Enhances text with expressive emojis. |
| `@typi` | General AI prompt execution / text generation. |

#### C. Custom AI Commands
Users can declare custom `@` commands in `triggers.toml`:
```toml
[[command]]
trigger = "@linkedin"
prompt = "Rewrite the following as a viral LinkedIn post. Output ONLY the result."

[[command]]
trigger = "@tweet"
prompt = "Rewrite the following into a punchy tweet under 280 characters."
```

### 3. Architecture & Technical Design

```
+-------------------------------------------------------------------+
|                        Windows Operating System                   |
|  (Notepad, Chrome, WhatsApp, VS Code, Slack, Word, Discord, etc.) |
+-------------------------------------------------------------------+
                                  |
                        [Global Keyboard Hook]
                                  |
                                  v
+-------------------------------------------------------------------+
|                         src/hook.rs                               |
|   - Listens to raw keypresses via rdev                             |
|   - Ignores modifier state wipes                                   |
|   - Captures printable chars into 2000-char buffer                 |
+-------------------------------------------------------------------+
                                  |
                                  v
+-------------------------------------------------------------------+
|                        src/matcher.rs                             |
|   - Checks for static trigger equality                            |
|   - Parses trailing @commands (e.g. "my text @fix")               |
+-------------------------------------------------------------------+
                                  |
                                  v
+-------------------------------------------------------------------+
|                          src/ai.rs                                |
|   - Connects to Google Gemini REST API                            |
|   - Multi-model fallback (gemini-2.5-flash -> 2.0 -> 1.5)        |
|   - Offline rule-based fallback if offline/no key                 |
+-------------------------------------------------------------------+
                                  |
                                  v
+-------------------------------------------------------------------+
|                       src/expander.rs                             |
|   - Sends Backspaces to erase typed trigger                        |
|   - Pastes AI result via clipboard (Ctrl+V)                       |
|   - Restores user's previous clipboard content                    |
+-------------------------------------------------------------------+
```

---

## 🔮 Future Roadmap & Enhancements

### Implemented future-scope additions

1. **AI activity feedback** — the desktop editor footer now shows a live spinner and request state while an inline command is running. Typing again cancels a delayed replacement, and switching windows safely skips it.
2. **Context-aware sessions** — TextSwitch retains the last four AI turns per active app window in memory, giving follow-up commands useful local context without sharing it across applications or persisting it to disk.
3. **Dynamic placeholders** — static templates support `{date}`, `{time}`, `{clipboard}`, and `{cursor}`. `{cursor}` returns the caret to its marker after pasting.
4. **Expanded keyboard capture** — the hook now keeps brackets, backticks, backslashes, tabs, and newlines in the rolling command buffer in addition to the existing shifted-symbol handling.

### Remaining roadmap

1. **Cursor-adjacent toast overlay**
   - Display a sleek floating loader near the text cursor or taskbar while an AI command is being processed over the network.
2. **Custom Keyboard Layout Abstraction**
   - Integrate `rdev::KeyboardState` for native international keyboard layout resolution.

---

## 🧪 Verification & Build Status
- **Release Executable Path**: `target/release/textswitch.exe`
- **Build Status**: 100% Clean release compilation with `z` opt-level & LTO.
- **Test Suite**: 36/36 tests passing.
