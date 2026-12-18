use crate::json::escape;
use crate::nucleo::Result;

pub fn grafico_svg(res: &Result) -> String {
    let h = 90 + res.items.len() * 46;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 {}\" role=\"img\" aria-label=\"ARA 1523 chart\"><rect width=\"900\" height=\"{}\" fill=\"#0b0d12\"/><text x=\"36\" y=\"48\" fill=\"#f4f1ea\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"bold\">ARA 1523 — Neighbor Dispute Mediator</text>", h, h);
    for (i, it) in res.items.iter().enumerate() {
        let y = 78 + i * 46;
        let w = ((it.value * 4.2) as i64).max(4);
        let title: String = it.title.chars().take(34).collect();
        s += &format!("<text x=\"36\" y=\"{}\" fill=\"#cfc8b8\" font-family=\"sans-serif\" font-size=\"17\">{}</text><rect x=\"380\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"#4ade80\"/><text x=\"{}\" y=\"{}\" fill=\"#f4f1ea\" font-family=\"sans-serif\" font-size=\"17\">{:.0}</text>",
            y + 17, escape(&title), y, w, 392 + w, y + 17, it.value);
    }
    s + "</svg>\n"
}
