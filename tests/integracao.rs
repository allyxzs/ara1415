use ara1415::{atlas_json, count_by_agency, count_by_decade, demo_json, distance_km, filtered, grafico_svg, nearest, web::PAGE, SITES};
use std::collections::BTreeSet;
#[test] fn atlas_has_crewed_and_robotic() {
    assert_eq!(filtered("crewed").len(), 6);
    assert!(filtered("robotic").len() >= 12);
    assert_eq!(SITES.len(), filtered("all").len());
}
#[test] fn nearest_apollo11_is_itself() {
    let (s, km) = nearest(0.67, 23.47, "all").unwrap();
    assert_eq!(s.name, "Apollo 11"); assert!(km < 0.01);
}
#[test] fn nearest_crewed_filter() {
    let (s, _) = nearest(-69.0, 32.0, "crewed").unwrap();
    assert_eq!(s.kind, "crewed");
}
#[test] fn distance_antipode() {
    let d = distance_km(0.0, 0.0, 0.0, 180.0);
    assert!((d - std::f64::consts::PI * 1737.4).abs() < 1.0);
}
#[test] fn far_side_sites_exist() {
    assert!(SITES.iter().any(|s| s.lon.abs() > 90.0));
}
#[test] fn agencies_and_decades_sum() {
    assert_eq!(count_by_agency().iter().map(|e| e.1).sum::<usize>(), SITES.len());
    assert_eq!(count_by_decade().iter().map(|e| e.1).sum::<usize>(), SITES.len());
}
#[test] fn json_and_demo() {
    let j = atlas_json(0.67, 23.47, "all");
    assert!(j.contains("\"nearest\":\"Apollo 11\""));
    assert!(demo_json().contains("nearest_km"));
}
#[test] fn grafico_deterministic() { assert_eq!(grafico_svg(), grafico_svg()); }
fn keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("{}: {{", lang)).unwrap();
    let block = &PAGE[start..PAGE[start..].find("\n},").unwrap() + start];
    block.lines().filter_map(|l| {
        let l = l.trim();
        if l.starts_with('"') { l.split('"').nth(1).map(|s| s.to_string()) } else { None }
    }).collect()
}
#[test] fn i18n_same_keys() {
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    for t in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1415-lang"] {
        assert!(PAGE.contains(t), "{}", t);
    }
}
#[test] fn readmes_link() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(text.contains(other)); }
    }
}
