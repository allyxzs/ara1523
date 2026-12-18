use ara1523::grafico::grafico_svg;
use ara1523::json::{parse_input, result_json};
use ara1523::nucleo::{analyze, demo_input, Input};
use ara1523::web::{handle_request, PAGE};

#[test]
fn demo_plan_stages() {
    let r = analyze(&demo_input()).unwrap();
    assert_eq!(r.items.len(), 5);
    assert_eq!(r.items[0].status, "done_s");        // evidence gathered
    assert_eq!(r.items[1].status, "done_s");        // one talk attempt
    assert_eq!(r.items[2].status, "recommended_s"); // written note next
    assert!(r.warnings.iter().any(|w| w == "check_rules"));
    assert!(!r.warnings.iter().any(|w| w == "safety_first"));
}

#[test]
fn safety_risk_goes_urgent_and_warns() {
    let mut input = demo_input();
    input.safety_risk = true;
    input.severity = 5.0;
    let r = analyze(&input).unwrap();
    assert_eq!(r.items[4].status, "urgent_s");
    assert!(r.warnings.iter().any(|w| w == "safety_first"));
}

#[test]
fn little_evidence_warns() {
    let input = Input { issue: "x".into(), category: "pets".into(), severity: 2.0,
        attempts: 0.0, evidence_items: 0.0, relationship: 3.0, safety_risk: false };
    let r = analyze(&input).unwrap();
    assert!(r.warnings.iter().any(|w| w == "gather_evidence"));
    assert_eq!(r.items[0].status, "recommended_s");
}

#[test]
fn empty_issue_errors_and_json_roundtrip() {
    let mut input = demo_input();
    input.issue = "  ".into();
    assert!(analyze(&input).is_err());
    let parsed = parse_input(&std::fs::read_to_string("exemplo/conflito.json").unwrap()).unwrap();
    let r = analyze(&parsed).unwrap();
    assert!(result_json(&r).contains("\"agent\": \"ara1523\""));
}

#[test]
fn grafico_deterministic() {
    let r = analyze(&demo_input()).unwrap();
    assert_eq!(grafico_svg(&r), grafico_svg(&r));
}

#[test]
fn http_routes() {
    let health = handle_request("GET /api/health HTTP/1.1\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara1523\"") && health.contains("\"porta\":15230"));
    assert!(handle_request("GET /api/demo HTTP/1.1\r\n\r\n").contains("200"));
    let body = std::fs::read_to_string("exemplo/conflito.json").unwrap();
    let req = format!("POST /api/mediate HTTP/1.1\r\n\r\n{}", body);
    assert!(handle_request(&req).contains("200"));
    assert!(handle_request("POST /api/mediate HTTP/1.1\r\n\r\n{bad").contains("400"));
}

#[test]
fn page_trilingual_and_readmes() {
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "localStorage.getItem(\"ara1523-lang\")||\"en\"",
                 "localStorage.setItem(\"ara1523-lang\"", "<html lang=\"en\">"] {
        assert!(PAGE.contains(want), "page missing {}", want);
    }
    // same key count per dictionary: count occurrences of a few sentinel keys
    for key in ["\"script_open\"", "\"script_close\"", "\"safety_first\"", "\"gather_evidence\""] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {} must exist in en/pt/es", key);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap();
        let head = &text[..text.len().min(1200)];
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f { assert!(head.contains(other), "{} must link {}", f, other); }
        }
        assert!(text.contains("assets/demo.gif") && text.contains("127.0.0.1:15230"));
    }
}
