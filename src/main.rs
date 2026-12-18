use ara1523::grafico::grafico_svg;
use ara1523::json::{parse_input, result_json};
use ara1523::nucleo::{analyze, demo_input};
use ara1523::web::handle_request;
use std::io::{Read, Write};
use std::net::TcpListener;

const PORT: u16 = 15230;

fn disclaimer(lang: &str) -> &'static str {
    match lang {
        "pt" => "Limites honestos: ajuda de planejamento com roteiros genéricos, não é aconselhamento jurídico nem um mediador. Regras de barulho, áreas comuns e multas variam por condomínio e município. Se houver ameaça ou risco à segurança, procure as autoridades locais em vez de confrontar; para disputas formais consulte um profissional qualificado ou serviço de mediação.",
        "es" => "Límites honestos: ayuda de planificación con guiones genéricos, no es asesoramiento jurídico ni un mediador. Las reglas de ruido, zonas comunes y multas varían según el condominio y el municipio. Si hay amenaza o riesgo para la seguridad, contacta a las autoridades locales en lugar de confrontar; para disputas formales consulta a un profesional cualificado o servicio de mediación.",
        _ => "Honest limits: a planning aid with generic scripts, not legal advice and not a mediator. Rules on noise, common areas and fines vary by condominium and municipality. If there is any threat or safety risk, contact local authorities instead of confronting; for formal disputes consult a qualified professional or mediation service.",
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut lang = "en".to_string();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() { lang = raw[i + 1].clone(); i += 2; }
        else { args.push(raw[i].clone()); i += 1; }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let run = |input: &ara1523::nucleo::Input| -> i32 {
        match analyze(input) {
            Ok(res) => { println!("{}", result_json(&res)); 0 }
            Err(e) => { eprintln!("{}", e); 1 }
        }
    };
    let code = match cmd {
        "--version" | "version" => { println!("ara1523 1.0.0"); 0 }
        "demo" => { let c = run(&demo_input()); eprintln!("{}", disclaimer(&lang)); c }
        "mediate" => {
            if args.len() < 2 { eprintln!("usage: ara1523 mediate <file.json>"); 2 }
            else {
                match std::fs::read_to_string(&args[1]).map_err(|e| e.to_string())
                    .and_then(|s| parse_input(&s)) {
                    Ok(input) => run(&input),
                    Err(e) => { eprintln!("{}", e); 1 }
                }
            }
        }
        "grafico" => {
            let svg = grafico_svg(&analyze(&demo_input()).unwrap());
            if args.len() > 1 {
                match std::fs::write(&args[1], svg) { Ok(()) => 0, Err(e) => { eprintln!("{}", e); 1 } }
            } else { print!("{}", svg); 0 }
        }
        "serve" => {
            let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
            println!("ARA 1523 Neighbor Dispute Mediator at http://127.0.0.1:{}", PORT);
            for stream in listener.incoming() {
                if let Ok(mut s) = stream {
                    let mut buf = [0u8; 65536];
                    let n = s.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    let _ = s.write_all(handle_request(&req).as_bytes());
                }
            }
            0
        }
        _ => { eprintln!("usage: ara1523 [demo|mediate <file.json>|grafico [out.svg]|serve|--version] [--lang en|pt|es]"); 2 }
    };
    std::process::exit(code);
}
