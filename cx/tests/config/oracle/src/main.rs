// Oracle: Rust 0.2.26 config_from_bytes + config_document + to_vec_pretty, copied from src/main.rs,
// src/web_preferences.rs and minicon-web parse_http_proxy_endpoint. stdin: one hex input per line;
// stdout: hex of the written document, or "ERR" when parse_config refuses (then defaults => "{}").
use minicon_core::json;
use std::io::BufRead;
fn valid_term(v: String) -> Option<String> {
    let ok = !v.is_empty() && v.len() <= 64 && v.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'));
    ok.then_some(v)
}
fn valid_backend(v: String) -> Option<String> { matches!(v.as_str(), "conpty" | "rust-console" | "console-agent" | "agent").then_some(v) }
fn tag(v: Option<String>, set: &[&str]) -> Option<String> { v.filter(|s| set.contains(&s.as_str())) }
fn parse_ep(raw: &str) -> Option<(String, String)> {
    let raw = raw.trim();
    if raw.len() > 2048 { return None; }
    let a = raw.strip_prefix("http://")?;
    let a = a.strip_suffix('/').unwrap_or(a);
    let (host, port) = a.rsplit_once(':')?;
    if host.is_empty() || !host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)) || port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) { return None; }
    let port = port.parse::<u16>().ok().filter(|p| *p != 0)?;
    Some((host.to_owned(), port.to_string()))
}
fn norm(input: &str) -> Option<String> {
    let input = input.trim();
    if input.is_empty() { return None; }
    let (h, p) = parse_ep(input)?;
    Some(format!("http://{h}:{p}").to_ascii_lowercase())
}
fn norm_all(o: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for x in o {
        if let Some(e) = norm(&x) { if !out.contains(&e) && out.len() < 8 { out.push(e); } }
        if out.len() == 8 { break; }
    }
    out
}
fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let bytes: Vec<u8> = (0..line.len() / 2).map(|i| u8::from_str_radix(&line[2 * i..2 * i + 2], 16).unwrap()).collect();
        let mut f: Vec<(&'static str, json::JsonValue)> = Vec::new();
        let tagp = match json::parse_config(&bytes) {
            Err(_) => "E",
            Ok(c) => {
                if let Some(s) = c.font_size { f.push(("font_size", json::decimal(s))); }
                if let Some(v) = c.cols { f.push(("cols", v.into())); }
                if let Some(v) = c.rows { f.push(("rows", v.into())); }
                if let Some(v) = tag(c.theme, &["neutral", "docs", "paper", "dark"]) { f.push(("theme", v.into())); }
                if let Some(v) = tag(c.language, &["en", "zh-hans", "zh-hant"]) { f.push(("language", v.into())); }
                if let Some(v) = c.notes { f.push(("notes", v.into())); }
                if let Some(v) = c.term.and_then(valid_term) { f.push(("term", v.into())); }
                if let Some(v) = c.backend.and_then(valid_backend) { f.push(("backend", v.into())); }
                if let Some(v) = c.browser_http_proxy { f.push(("browser.http_proxy", v.into())); }
                if let Some(v) = c.browser_https_proxy { f.push(("browser.https_proxy", v.into())); }
                if let Some(v) = c.browser_no_proxy { f.push(("browser.no_proxy", v.into())); }
                let o = norm_all(c.browser_proxy_options);
                if !o.is_empty() { f.push(("browser.proxy_options", json::JsonValue::Array(o.into_iter().map(Into::into).collect()))); }
                "K"
            }
        };
        let out = json::to_vec_pretty(&json::object(f));
        println!("{tagp} {}", out.iter().map(|b| format!("{b:02x}")).collect::<String>());
    }
}
