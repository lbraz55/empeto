//! A fachada lê o banco real da 0.9.1 (tests/fixtures/0.9.1) com os mesmos números e textos da versão Slint.
use empeto_ffi::*;
use serde_json::Value;

const FIX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/0.9.1");

fn open_fixture(dir: &std::path::Path) -> std::sync::Arc<EmpetoCore> {
    let files = dir.join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::create_dir_all(dir.join("cache")).unwrap();
    std::fs::copy(format!("{FIX}/workout.db"), files.join("workout.db")).unwrap();
    let s = |p: std::path::PathBuf| p.to_string_lossy().to_string();
    EmpetoCore::open(s(files), s(dir.join("cache")), "pt-BR".into()).unwrap()
}

#[test]
fn reads_the_0_9_1_data_with_the_same_numbers_and_texts() {
    let r: Value = serde_json::from_str(&std::fs::read_to_string(format!("{FIX}/reference-0.9.1.json")).unwrap()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let core = open_fixture(dir.path());

    let plans = core.plans().unwrap();
    let subtitles: Vec<&str> = plans.iter().map(|p| p.subtitle.as_str()).collect();
    assert_eq!(subtitles, ["2 dia(s) · 2 exercício(s) · Sequência A → B", "3 dia(s) · 10 exercício(s) · Seg, Ter, Qua, Qui, Sex"]);
    let abc = plans.iter().find(|p| p.name == "Hipertrofia ABC").unwrap();
    let detail = core.plan(abc.id).unwrap();
    assert_eq!(detail.days.len(), 3);
    assert_eq!(detail.days.iter().map(|d| d.exercises.len()).sum::<usize>(), 10);
    let supino = &detail.days[0].exercises[0];
    assert_eq!(supino.target, "4 × 8–12 · 40 kg · descanso 1:30");
    assert_eq!(supino.illustration, "bench-press");
    assert_eq!((supino.name.as_str(), supino.sets, supino.load_g), ("Supino reto com barra", 4, 40_000));

    let h = core.history(100).unwrap();
    // Datas dependem do fuso do aparelho; os demais textos não.
    let subs: Vec<&str> = h.items.iter().map(|x| x.subtitle.as_str()).collect();
    assert_eq!(
        subs,
        [
            "4 exercício(s) · 13 série(s) · volume 5.796 kg · 0 min",
            "4 exercício(s) · 13 série(s) · volume 4.963 kg · 0 min",
            "4 exercício(s) · 13 série(s) · volume 4.971 kg · 0 min",
        ]
    );
    let rh = r["history"].as_array().unwrap();
    assert_eq!(h.total as usize, rh.len());
    for (row, e) in h.items.iter().zip(rh) {
        assert_eq!(row.id, e["id"].as_i64().unwrap());
        assert_eq!((row.sets, row.volume_g), (e["sets"].as_i64().unwrap(), e["volume_g"].as_i64().unwrap()));
    }

    let d = core.session_detail(h.items[0].id).unwrap();
    assert_eq!(d.title, "Hipertrofia ABC — Treino A — Peito e tríceps");
    assert_eq!(d.summary, "13 série(s) · volume 5.796 kg");
    assert_eq!(d.notes, "Boa sessão, carga subiu.");
    assert_eq!(d.exercises.len(), 4);
    assert_eq!(d.exercises[0].subtitle, "Peito · Composto · descanso planejado 1:30");
    assert_eq!(d.exercises[0].lines[0], "Série 1: 45 kg × 12  (plan. 40 kg × 8–12)");

    let hex = core.history_exercises().unwrap();
    let re = r["evolution"].as_array().unwrap();
    assert_eq!(hex.len(), re.len());
    let pts = core.evolution(hex[0].key.clone(), Period::All).unwrap();
    assert_eq!(pts.len(), re[0]["points"].as_array().unwrap().len());

    let m = &r["month_report"];
    let rep = core.month_report(m["year"].as_i64().unwrap() as i32, m["month"].as_u64().unwrap() as u32).unwrap();
    assert_eq!((rep.sessions, rep.sets, rep.volume_g), (3, 39, m["volume_g"].as_i64().unwrap()));
    assert_eq!(rep.volume_text, "15.730 kg");
    let muscles: Vec<(String, i64)> = rep.muscles.iter().map(|x| (x.name.clone(), x.count)).collect();
    assert_eq!(muscles, [("Peito".to_string(), 30), ("Tríceps".to_string(), 9)]);

    let page = core.exercises(ExerciseQuery { text: "supino".into(), ..Default::default() }, 3).unwrap();
    assert_eq!(page.items.len(), 3);
    assert!(page.total >= 5);
    assert!(!core.search("hipertrofia".into()).unwrap().is_empty());
    assert!(core.diary(10).unwrap().iter().any(|e| e.notes == "Boa sessão, carga subiu."));
}
