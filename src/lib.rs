//! ARA 1415 Lunar Landing Atlas — core (std only).
pub mod web;
#[derive(Clone, Copy, Debug)]
pub struct Site { pub name: &'static str, pub lat: f64, pub lon: f64, pub year: i32, pub agency: &'static str, pub kind: &'static str }
pub const MOON_RADIUS_KM: f64 = 1737.4;
pub const SITES: &[Site] = &[
    Site { name: "Apollo 11", lat: 0.67, lon: 23.47, year: 1969, agency: "NASA", kind: "crewed" },
    Site { name: "Apollo 12", lat: -3.01, lon: -23.42, year: 1969, agency: "NASA", kind: "crewed" },
    Site { name: "Apollo 14", lat: -3.65, lon: -17.47, year: 1971, agency: "NASA", kind: "crewed" },
    Site { name: "Apollo 15", lat: 26.13, lon: 3.63, year: 1971, agency: "NASA", kind: "crewed" },
    Site { name: "Apollo 16", lat: -8.97, lon: 15.51, year: 1972, agency: "NASA", kind: "crewed" },
    Site { name: "Apollo 17", lat: 20.19, lon: 30.77, year: 1972, agency: "NASA", kind: "crewed" },
    Site { name: "Luna 2", lat: 29.1, lon: 0.0, year: 1959, agency: "USSR", kind: "robotic" },
    Site { name: "Luna 9", lat: 7.08, lon: -64.37, year: 1966, agency: "USSR", kind: "robotic" },
    Site { name: "Luna 17", lat: 38.28, lon: -35.0, year: 1970, agency: "USSR", kind: "robotic" },
    Site { name: "Luna 21", lat: 25.85, lon: 30.45, year: 1973, agency: "USSR", kind: "robotic" },
    Site { name: "Surveyor 1", lat: -2.47, lon: -43.34, year: 1966, agency: "NASA", kind: "robotic" },
    Site { name: "Surveyor 3", lat: -2.94, lon: -23.34, year: 1967, agency: "NASA", kind: "robotic" },
    Site { name: "Chang'e 3", lat: 44.12, lon: -19.51, year: 2013, agency: "CNSA", kind: "robotic" },
    Site { name: "Chang'e 4", lat: -45.44, lon: 177.6, year: 2019, agency: "CNSA", kind: "robotic" },
    Site { name: "Chang'e 5", lat: 43.06, lon: -51.92, year: 2020, agency: "CNSA", kind: "robotic" },
    Site { name: "Chang'e 6", lat: -41.64, lon: 153.99, year: 2024, agency: "CNSA", kind: "robotic" },
    Site { name: "Chandrayaan-3", lat: -69.37, lon: 32.35, year: 2023, agency: "ISRO", kind: "robotic" },
    Site { name: "SLIM", lat: -13.32, lon: 25.25, year: 2024, agency: "JAXA", kind: "robotic" },
    Site { name: "Odysseus", lat: -80.13, lon: 1.44, year: 2024, agency: "Commercial", kind: "robotic" },
];
pub fn distance_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let h = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * MOON_RADIUS_KM * h.sqrt().min(1.0).asin()
}
pub fn filtered(kind: &str) -> Vec<&'static Site> {
    SITES.iter().filter(|s| kind == "all" || s.kind == kind).collect()
}
pub fn nearest(lat: f64, lon: f64, kind: &str) -> Option<(&'static Site, f64)> {
    filtered(kind).into_iter().map(|s| (s, distance_km(lat, lon, s.lat, s.lon)))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
}
pub fn count_by_agency() -> Vec<(&'static str, usize)> {
    let mut out: Vec<(&'static str, usize)> = Vec::new();
    for s in SITES { if let Some(e) = out.iter_mut().find(|e| e.0 == s.agency) { e.1 += 1; } else { out.push((s.agency, 1)); } }
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0))); out
}
pub fn count_by_decade() -> Vec<(i32, usize)> {
    let mut out: Vec<(i32, usize)> = Vec::new();
    for s in SITES { let d = s.year / 10 * 10; if let Some(e) = out.iter_mut().find(|e| e.0 == d) { e.1 += 1; } else { out.push((d, 1)); } }
    out.sort(); out
}
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn atlas_json(lat: f64, lon: f64, kind: &str) -> String {
    let kind = if ["all", "crewed", "robotic"].contains(&kind) { kind } else { "all" };
    let (site, km) = nearest(lat, lon, kind).unwrap();
    let agencies: Vec<String> = count_by_agency().iter().map(|(a, c)| format!(r#""{}":{}"#, esc(a), c)).collect();
    let decades: Vec<String> = count_by_decade().iter().map(|(d, c)| format!(r#""{}s":{}"#, d, c)).collect();
    let list: Vec<String> = filtered(kind).iter().map(|s| format!(
        r#"{{"name":"{}","lat":{},"lon":{},"year":{},"agency":"{}","kind":"{}","far_side":{}}}"#,
        esc(s.name), s.lat, s.lon, s.year, esc(s.agency), s.kind, s.lon.abs() > 90.0)).collect();
    format!(r#"{{"query":{{"lat":{},"lon":{},"kind":"{}"}},"nearest":"{}","nearest_km":{:.1},"nearest_year":{},"nearest_agency":"{}","sites_total":{},"sites_shown":{},"crewed":{},"robotic":{},"by_agency":{{{}}},"by_decade":{{{}}},"sites":[{}]}}"#,
        lat, lon, kind, esc(site.name), km, site.year, esc(site.agency), SITES.len(), filtered(kind).len(),
        filtered("crewed").len(), filtered("robotic").len(), agencies.join(","), decades.join(","), list.join(","))
}
pub fn demo_json() -> String { atlas_json(0.67, 23.47, "all") }
pub fn grafico_svg() -> String {
    let decades = count_by_decade();
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 420\">\n<rect width=\"900\" height=\"420\" fill=\"#0a0a0f\"/>\n<text x=\"40\" y=\"44\" fill=\"#f4f4f5\" font-family=\"sans-serif\" font-size=\"24\">Lunar Landing Atlas — sites by decade</text>\n");
    for (i, (d, c)) in decades.iter().enumerate() {
        let x = 80 + i * 120; let h = *c as f64 * 34.0; let y = 350.0 - h;
        s += &format!("<rect x=\"{}\" y=\"{:.1}\" width=\"72\" height=\"{:.1}\" rx=\"10\" fill=\"#d6d3d1\"/>\n<text x=\"{}\" y=\"380\" fill=\"#d4d4d8\" font-family=\"sans-serif\" font-size=\"16\">{}s</text>\n<text x=\"{}\" y=\"{:.1}\" fill=\"#fafaf9\" font-family=\"sans-serif\" font-size=\"18\">{}</text>\n",
            x, y, h, x, d, x + 28, y - 10.0, c);
    }
    s += "</svg>\n"; s
}
