use crate::nucleo::Plan;

pub fn grafico_svg(p: &Plan) -> String {
    let max_h = p.curve.last().map(|c| c.0).unwrap_or(1.0).max(1.0);
    let mut pts = String::new();
    for (h, r) in &p.curve {
        let x = 70.0 + (h / max_h) * 620.0;
        let y = 330.0 - (r / 240.0) * 240.0;
        pts.push_str(&format!("{:.1},{:.1} ", x, y));
    }
    let peak_x = 70.0 + (p.peak_hours / max_h) * 620.0;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 390\" font-family=\"sans-serif\">\
<rect width=\"760\" height=\"390\" fill=\"#0b1220\"/>\
<text x=\"32\" y=\"44\" fill=\"#eef4fb\" font-size=\"24\" font-weight=\"bold\">ARA 1907 · starter rise % vs hours</text>\
<line x1=\"{peak_x:.1}\" x2=\"{peak_x:.1}\" y1=\"70\" y2=\"330\" stroke=\"#fb923c\" stroke-width=\"3\" stroke-dasharray=\"7 6\"/>\
<text x=\"{peak_x:.1}\" y=\"62\" fill=\"#fb923c\" font-size=\"14\" font-weight=\"bold\" text-anchor=\"middle\">peak {peak:.1}h</text>\
<polyline points=\"{pts}\" fill=\"none\" stroke=\"#facc15\" stroke-width=\"5\" stroke-linejoin=\"round\"/>\
<text x=\"70\" y=\"358\" fill=\"#c8d6e4\" font-size=\"13\">0h</text>\
<text x=\"690\" y=\"358\" fill=\"#c8d6e4\" font-size=\"13\" text-anchor=\"end\">{max_h:.1}h</text></svg>\n",
        peak_x = peak_x, peak = p.peak_hours, pts = pts.trim(), max_h = max_h)
}
