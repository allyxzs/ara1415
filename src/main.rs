use std::io::{Read, Write};
use std::net::TcpListener;
use ara1415::{atlas_json, demo_json, grafico_svg, web::PAGE};
const PORT: u16 = 14150;
fn num(src: &str, key: &str, default: f64) -> f64 {
    let pat = format!("\"{}\"", key);
    if let Some(i) = src.find(&pat) {
        let rest = &src[i + pat.len()..];
        if let Some(c) = rest.find(':') {
            let tail: String = rest[c + 1..].chars().skip_while(|ch| ch.is_whitespace())
                .take_while(|ch| ch.is_ascii_digit() || *ch == '-' || *ch == '.' || *ch == 'e' || *ch == 'E' || *ch == '+').collect();
            if let Ok(v) = tail.parse() { return v; }
        }
    }
    default
}
fn text(src: &str, key: &str, default: &str) -> String {
    let pat = format!("\"{}\"", key);
    if let Some(i) = src.find(&pat) {
        let rest = &src[i + pat.len()..];
        if let Some(c) = rest.find(':') {
            let tail = rest[c + 1..].trim_start();
            if let Some(stripped) = tail.strip_prefix('"') {
                if let Some(end) = stripped.find('"') { return stripped[..end].to_string(); }
            }
        }
    }
    default.to_string()
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:14150");
    println!("ARA 1415 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let read = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..read]).to_string();
            let first = req.lines().next().unwrap_or("");
            let (code, ctype, body): (&str, &str, String) =
                if first.starts_with("GET / ") { ("200 OK", "text/html; charset=utf-8", PAGE.to_string()) }
                else if first.starts_with("GET /api/health") { ("200 OK", "application/json", format!("{{\"ok\":true,\"agente\":\"ara1415\",\"porta\":{}}}", PORT)) }
                else if first.starts_with("GET /api/demo") { ("200 OK", "application/json", demo_json()) }
                else if first.starts_with("POST /api/atlas") {
                    let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
                    ("200 OK", "application/json", atlas_json(num(body, "lat", 0.0), num(body, "lon", 0.0), &text(body, "kind", "all")))
                } else { ("404 Not Found", "application/json", "{\"error\":\"not found\"}".to_string()) };
            let _ = write!(s, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang")).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") => println!("ara1415 {}", env!("CARGO_PKG_VERSION")),
        Some("demo") => println!("{}", demo_json()),
        Some("atlas") => {
            let src = std::fs::read_to_string(args.get(1).expect("usage: atlas <file.json>")).expect("read example");
            println!("{}", atlas_json(num(&src, "lat", 0.0), num(&src, "lon", 0.0), &text(&src, "kind", "all")));
        }
        Some("grafico") => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, grafico_svg()).expect("write grafico"); println!("{}", out);
        }
        Some("serve") => serve(),
        _ => println!("usage: ara1415 demo | atlas <file.json> | grafico <out.svg> | serve | --version"),
    }
}
