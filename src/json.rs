//! Minimal JSON helpers (no external crates): field extraction + result encoding.
use crate::nucleo::{Input, Result};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => { if let Some(n) = chars.next() { out.push(n); } }
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}

fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start().strip_prefix(':').map(|s| s.trim_start());
        if let Some(rest) = rest { return rest.starts_with("true"); }
    }
    false
}

pub fn parse_input(s: &str) -> std::result::Result<Input, String> {
    Ok(Input {
        issue: field_str(s, "issue").ok_or("missing issue")?,
        category: field_str(s, "category").unwrap_or_default(),
        severity: field_num(s, "severity").unwrap_or(3.0),
        attempts: field_num(s, "attempts").unwrap_or(0.0),
        evidence_items: field_num(s, "evidence_items").unwrap_or(0.0),
        relationship: field_num(s, "relationship").unwrap_or(3.0),
        safety_risk: field_bool(s, "safety_risk"),
    })
}

fn num(v: f64) -> String {
    if v == v.trunc() { format!("{:.0}", v) } else { format!("{:.1}", v) }
}

pub fn result_json(r: &Result) -> String {
    let metrics: Vec<String> = r.metrics.iter()
        .map(|m| format!("{{\"label\":\"{}\",\"value\":{}}}", escape(&m.label), num(m.value))).collect();
    let items: Vec<String> = r.items.iter()
        .map(|it| format!("{{\"title\":\"{}\",\"detail\":\"{}\",\"status\":\"{}\",\"value\":{}}}",
            escape(&it.title), escape(&it.detail), escape(&it.status), num(it.value))).collect();
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    let steps: Vec<String> = r.steps.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!("{{\n  \"agent\": \"{}\",\n  \"score\": {},\n  \"metrics\": [{}],\n  \"items\": [{}],\n  \"warnings\": [{}],\n  \"steps\": [{}]\n}}",
        r.agent, num(r.score), metrics.join(", "), items.join(", "), warnings.join(", "), steps.join(", "))
}
