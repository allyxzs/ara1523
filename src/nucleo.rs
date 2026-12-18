//! Core: stage a neighbor-dispute plan from severity/attempts/evidence.

#[derive(Debug, Clone)]
pub struct Input {
    pub issue: String,
    pub category: String,
    pub severity: f64,
    pub attempts: f64,
    pub evidence_items: f64,
    pub relationship: f64,
    pub safety_risk: bool,
}

#[derive(Debug, Clone)]
pub struct Metric { pub label: String, pub value: f64 }
#[derive(Debug, Clone)]
pub struct Item { pub title: String, pub detail: String, pub status: String, pub value: f64 }
#[derive(Debug, Clone)]
pub struct Result {
    pub agent: String,
    pub score: f64,
    pub metrics: Vec<Metric>,
    pub items: Vec<Item>,
    pub warnings: Vec<String>,
    pub steps: Vec<String>,
}

pub fn demo_input() -> Input {
    Input {
        issue: "Loud music after 22:00 on weekends".into(),
        category: "noise".into(),
        severity: 3.0,
        attempts: 1.0,
        evidence_items: 4.0,
        relationship: 4.0,
        safety_risk: false,
    }
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 { v.min(hi).max(lo) }
fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn analyze(input: &Input) -> std::result::Result<Result, String> {
    if input.issue.trim().is_empty() {
        return Err("missing issue".into());
    }
    let severity = clamp(input.severity, 1.0, 5.0);
    let attempts = input.attempts.max(0.0);
    let evidence = input.evidence_items.max(0.0);
    let relationship = clamp(input.relationship, 1.0, 5.0);

    let readiness = round1(clamp(
        (evidence * 10.0).min(30.0)
            + (attempts * 10.0).min(20.0)
            + relationship * 6.0
            + (6.0 - severity) * 4.0,
        0.0, 100.0,
    ));

    // Stage ladder: document -> calm talk -> written note -> mediation -> formal.
    // Attempts already made mark early stages done; the next one is recommended.
    let stages = ["document", "calm_talk", "written_note", "mediation", "formal_route"];
    let done_up_to = if evidence >= 2.0 { 1 } else { 0 } + (attempts as usize).min(2);
    let mut items = Vec::new();
    for (i, stage) in stages.iter().enumerate() {
        let (status, value) = if input.safety_risk && i == 4 {
            ("urgent_s", 100.0)
        } else if i < done_up_to {
            ("done_s", 100.0)
        } else if i == done_up_to {
            ("recommended_s", readiness)
        } else {
            ("later_s", (readiness - (i - done_up_to) as f64 * 15.0).max(5.0))
        };
        items.push(Item {
            title: stage.to_string(),
            detail: format!("{} · severity {:.0}/5 · attempts {:.0} · evidence {:.0}",
                input.issue, severity, attempts, evidence),
            status: status.into(),
            value: round1(value),
        });
    }

    let mut warnings: Vec<String> = Vec::new();
    let warn = |c: &str, warnings: &mut Vec<String>| {
        if !warnings.iter().any(|w| w == c) { warnings.push(c.into()); }
    };
    if input.safety_risk || severity >= 5.0 { warn("safety_first", &mut warnings); }
    if evidence < 2.0 { warn("gather_evidence", &mut warnings); }
    if severity >= 4.0 { warn("avoid_escalation", &mut warnings); }
    if !input.category.trim().is_empty() { warn("check_rules", &mut warnings); }

    Ok(Result {
        agent: "ara1523".into(),
        score: readiness,
        metrics: vec![
            Metric { label: "severity".into(), value: severity },
            Metric { label: "attempts".into(), value: attempts },
            Metric { label: "evidence".into(), value: evidence },
            Metric { label: "relationship".into(), value: relationship },
            Metric { label: "readiness".into(), value: readiness },
        ],
        items,
        warnings,
        steps: vec!["script_open".into(), "script_fact".into(), "script_request".into(), "script_close".into()],
    })
}
