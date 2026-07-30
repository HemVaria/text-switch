use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Built-in prompt instructions for default @commands
pub fn get_default_prompts() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert(
        "@fix",
        "Fix all grammar, spelling, punctuation, and typographical errors in the following text. Preserve the original meaning and formatting. Output ONLY the corrected text without explanations."
    );
    map.insert(
        "@improve",
        "Improve the writing quality, vocabulary, and sentence structure of the following text while keeping it concise and natural. Output ONLY the improved text."
    );
    map.insert(
        "@polite",
        "Rewrite the following text to sound polite, professional, and respectful. Output ONLY the rewritten text."
    );
    map.insert(
        "@casual",
        "Rewrite the following text in a warm, friendly, casual tone. Output ONLY the rewritten text."
    );
    map.insert(
        "@rephrase",
        "Rephrase the following text to convey the exact same idea using different words. Output ONLY the rephrased text."
    );
    map.insert(
        "@summ",
        "Summarize the following text concisely. Output ONLY the summary."
    );
    map.insert(
        "@expand",
        "Expand the following draft with helpful context, details, and clarity. Output ONLY the expanded text."
    );
    map.insert(
        "@bullet",
        "Convert the main points of the following text into clear bullet points. Output ONLY the bullet list."
    );
    map.insert(
        "@translate",
        "Translate the following text into clear, natural English (or the primary target language). Output ONLY the translation."
    );
    map.insert(
        "@emoji",
        "Add appropriate, expressive emojis throughout the text to make it lively. Output ONLY the enhanced text."
    );
    map.insert(
        "@typi",
        "Act as an expert writing assistant. Fulfill the request or complete the text professionally. Output ONLY the final result."
    );
    map
}

#[derive(Serialize)]
struct GeminiPart {
    text: String,
}

#[derive(Serialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
}

#[derive(Serialize)]
struct GeminiConfig {
    temperature: f32,
    #[serde(rename = "maxOutputTokens")]
    max_output_tokens: u32,
}

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<GeminiContent>,
    #[serde(rename = "generationConfig")]
    generation_config: GeminiConfig,
}

#[derive(Deserialize)]
struct GeminiPartResponse {
    text: Option<String>,
}

#[derive(Deserialize)]
struct GeminiContentResponse {
    parts: Option<Vec<GeminiPartResponse>>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: Option<GeminiContentResponse>,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

#[derive(Deserialize)]
struct GeminiModelItem {
    name: String,
}

#[derive(Deserialize)]
struct GeminiModelListResponse {
    models: Option<Vec<GeminiModelItem>>,
}

/// Fetch list of active models directly from Google AI Studio REST API
pub fn fetch_available_models(api_key: &str) -> String {
    if api_key.trim().is_empty() {
        return "Please enter a Gemini API Key to fetch available models.".to_string();
    }
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models?key={}", api_key.trim());
    let client = match reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(8)).build() {
        Ok(c) => c,
        Err(e) => return format!("HTTP Error: {e}"),
    };

    match client.get(&url).send() {
        Ok(res) => {
            if res.status().is_success() {
                if let Ok(parsed) = res.json::<GeminiModelListResponse>() {
                    if let Some(list) = parsed.models {
                        let names: Vec<String> = list.into_iter().map(|m| m.name.replace("models/", "")).collect();
                        return format!("Active Models ({}): {}", names.len(), names.join(", "));
                    }
                }
                "Fetched models list successfully.".to_string()
            } else {
                let err_text = res.text().unwrap_or_default();
                let short_err = if err_text.len() > 150 { &err_text[..150] } else { &err_text };
                format!("Fetch Models Failed: {short_err}")
            }
        }
        Err(e) => format!("Network error fetching models: {e}"),
    }
}

/// Execute AI transformation using Gemini API with full error logging
pub fn transform(
    input_text: &str,
    cmd_trigger: &str,
    api_key: &str,
    user_model: &str,
    custom_commands: &HashMap<String, String>,
) -> (String, String) {
    transform_with_context(
        input_text,
        cmd_trigger,
        api_key,
        user_model,
        custom_commands,
        &[],
    )
}

/// Execute an AI transformation, optionally carrying recent turns from the
/// current application window. Context stays in memory only and is bounded by
/// the hook before it reaches this function.
pub fn transform_with_context(
    input_text: &str,
    cmd_trigger: &str,
    api_key: &str,
    user_model: &str,
    custom_commands: &HashMap<String, String>,
    context: &[(String, String)],
) -> (String, String) {
    let lower_cmd = cmd_trigger.to_lowercase();
    let default_map = get_default_prompts();

    let prompt_instruction = if let Some(prompt) = custom_commands.get(&lower_cmd) {
        prompt.as_str()
    } else if let Some(prompt) = default_map.get(lower_cmd.as_str()) {
        *prompt
    } else {
        "Rewrite or complete the following text. Output ONLY the final result."
    };

    if !api_key.trim().is_empty() {
        let (res, log) = call_gemini_api_with_log(
            input_text,
            prompt_instruction,
            api_key.trim(),
            user_model,
            context,
        );
        println!("[TextSwitch AI Log] {log}");
        if let Ok(result) = res {
            if !result.trim().is_empty() {
                return (result.trim().to_string(), log);
            }
        }
        let offline_res = offline_fallback(input_text, &lower_cmd);
        return (offline_res, format!("{log} | Used Offline Fallback"));
    }

    let offline_res = offline_fallback(input_text, &lower_cmd);
    let log = "API Key empty -> Used Offline Fallback engine".to_string();
    println!("[TextSwitch AI Log] {log}");
    (offline_res, log)
}

fn call_gemini_api_with_log(
    input_text: &str,
    prompt_instruction: &str,
    api_key: &str,
    user_model: &str,
    context: &[(String, String)],
) -> (Result<String, String>, String) {
    let chosen_model = if user_model.trim().is_empty() {
        "gemini-1.5-flash"
    } else {
        user_model.trim()
    };

    let candidate_models = vec![
        chosen_model,
        "gemini-1.5-flash",
        "gemini-2.0-flash",
        "gemini-2.5-flash",
        "gemini-1.5-flash-8b",
        "gemini-1.5-pro",
    ];

    let context_block = if context.is_empty() {
        String::new()
    } else {
        let turns = context
            .iter()
            .map(|(input, output)| format!("User: {}\nAssistant: {}", input, output))
            .collect::<Vec<_>>()
            .join("\n\n");
        format!(
            "\n\nEarlier turns from this same app session (use only when relevant):\n{}",
            turns
        )
    };
    let full_prompt = format!(
        "{}{}\n\nInput Text:\n\"{}\"",
        prompt_instruction, context_block, input_text
    );
    let body = GeminiRequest {
        contents: vec![GeminiContent {
            parts: vec![GeminiPart { text: full_prompt }],
        }],
        generation_config: GeminiConfig {
            temperature: 0.3,
            max_output_tokens: 1024,
        },
    };

    let client = match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
    {
        Ok(c) => c,
        Err(e) => return (Err(e.to_string()), format!("HTTP Client Error: {e}")),
    };

    let mut log_trace = Vec::new();

    for model in candidate_models {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            model, api_key
        );

        match client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
        {
            Ok(res) => {
                let status = res.status();
                if res.status().is_success() {
                    match res.json::<GeminiResponse>() {
                        Ok(parsed) => {
                            if let Some(text) = parsed
                                .candidates
                                .and_then(|c| c.into_iter().next())
                                .and_then(|cand| cand.content)
                                .and_then(|cont| cont.parts)
                                .and_then(|parts| parts.into_iter().next())
                                .and_then(|p| p.text)
                            {
                                if !text.trim().is_empty() {
                                    let log = format!("Success with model '{model}' ({status})");
                                    return (Ok(text), log);
                                }
                            }
                            log_trace.push(format!("Model '{model}': empty text candidate response"));
                        }
                        Err(e) => log_trace.push(format!("Model '{model}': JSON parse error: {e}")),
                    }
                } else {
                    let err_body = res.text().unwrap_or_default();
                    let short_body = if err_body.len() > 150 { &err_body[..150] } else { &err_body };
                    log_trace.push(format!("Model '{model}' failed [{status}]: {short_body}"));
                }
            }
            Err(e) => {
                log_trace.push(format!("Model '{model}' network error: {e}"));
            }
        }
    }

    let full_log = log_trace.join(" | ");
    (Err(full_log.clone()), full_log)
}

fn offline_fallback(text: &str, cmd: &str) -> String {
    match cmd {
        "@fix" => {
            let mut s = text.to_string();
            s = s.replace("i has", "I have")
                .replace("I has", "I have")
                .replace("i is", "I am")
                .replace("teh", "the")
                .replace("dont", "don't")
                .replace("cant", "can't")
                .replace("Im", "I'm")
                .replace("asap", "as soon as possible");
            if let Some(first) = s.chars().next() {
                let upper = first.to_uppercase().to_string();
                s = format!("{}{}", upper, &s[first.len_utf8()..]);
            }
            if !s.ends_with('.') && !s.ends_with('!') && !s.ends_with('?') {
                s.push('.');
            }
            s
        }
        "@polite" => format!(
            "Dear team,\n\nI am writing regarding the following: {}.\n\nThank you for your help.\nBest regards,",
            text.trim()
        ),
        "@casual" => format!("Hey! Just sharing this: {} 😊", text.trim().to_lowercase()),
        "@bullet" => {
            let parts: Vec<&str> = text.split(|c| c == '.' || c == ',').filter(|s| !s.trim().is_empty()).collect();
            if parts.is_empty() {
                format!("• {}", text.trim())
            } else {
                parts.iter().map(|p| format!("• {}", p.trim())).collect::<Vec<_>>().join("\n")
            }
        }
        "@emoji" => format!("{} 🚀✨", text.trim()),
        _ => {
            let mut s = text.trim().to_string();
            if let Some(first) = s.chars().next() {
                let upper = first.to_uppercase().to_string();
                s = format!("{}{}", upper, &s[first.len_utf8()..]);
            }
            if !s.ends_with('.') && !s.ends_with('!') && !s.ends_with('?') {
                s.push('.');
            }
            s
        }
    }
}
