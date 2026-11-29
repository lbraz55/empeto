//! Compatibilidade com dados reais da 0.9.1 (tests/fixtures/0.9.1, gerados com o código da tag v0.9.1).
//! Garante que a versão atual abre o banco antigo, migra sem perder nada, restaura os backups e calcula os
//! mesmos números que a 0.9.1 calculava.

use empeto_core::import_export::backup::validate_backup;
use empeto_core::persistence::{schema_version, Db, SCHEMA_VERSION};
use serde_json::Value;
use std::path::{Path, PathBuf};

const FIX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/0.9.1");

fn reference() -> Value {
    serde_json::from_str(&std::fs::read_to_string(format!("{FIX}/reference-0.9.1.json")).unwrap()).unwrap()
}

/// Cópia do banco da 0.9.1 numa pasta temporária (abrir migra o arquivo).
fn copy_db(dir: &Path) -> PathBuf {
    let p = dir.join("workout.db");
    std::fs::copy(format!("{FIX}/workout.db"), &p).unwrap();
    p
}

/// Mesmos números que a 0.9.1 gravou em reference-0.9.1.json.
fn assert_same_numbers(db: &Db, r: &Value) {
    let c = db.counts().unwrap();
    let rc = &r["counts"];
    assert_eq!(
        (c.plans, c.exercises, c.sessions, c.sets),
        (rc["plans"].as_i64().unwrap(), rc["exercises"].as_i64().unwrap(), rc["sessions"].as_i64().unwrap(), rc["sets"].as_i64().unwrap())
    );
    let plans: Vec<(String, usize, usize)> = db
        .list_plans_full()
        .unwrap()
        .into_iter()
        .map(|p| (p.plan.name.clone(), p.days.len(), p.days.iter().map(|d| d.exercises.len()).sum()))
        .collect();
    let rplans: Vec<(String, usize, usize)> = r["plans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["name"].as_str().unwrap().into(), p["days"].as_u64().unwrap() as usize, p["exercises"].as_u64().unwrap() as usize))
        .collect();
    assert_eq!(plans, rplans);

    let hist = db.list_session_summaries_limit(None, None, None).unwrap();
    let rh = r["history"].as_array().unwrap();
    assert_eq!(hist.len(), rh.len());
    for (s, e) in hist.iter().zip(rh) {
        assert_eq!(s.id, e["id"].as_i64().unwrap());
        assert_eq!(s.plan_name, e["plan"].as_str().unwrap());
        assert_eq!(s.schedule_name, e["day"].as_str().unwrap());
        assert_eq!(s.started_at, e["started_at"].as_i64().unwrap());
        assert_eq!((s.exercises, s.sets, s.volume_g), (e["exercises"].as_i64().unwrap(), e["sets"].as_i64().unwrap(), e["volume_g"].as_i64().unwrap()));
        assert_eq!(s.ended_at.map(|x| x - s.started_at), e["duration_ms"].as_i64());
    }

    let hex = db.history_exercises().unwrap();
    let re = r["evolution"].as_array().unwrap();
    assert_eq!(hex.len(), re.len());
    for (h, e) in hex.iter().zip(re) {
        assert_eq!((h.key.as_str(), h.name.as_str(), h.sessions), (e["key"].as_str().unwrap(), e["name"].as_str().unwrap(), e["sessions"].as_i64().unwrap()));
        let pts = db.exercise_evolution(&h.key, None).unwrap();
        let rp = e["points"].as_array().unwrap();
        assert_eq!(pts.len(), rp.len());
        for (p, q) in pts.iter().zip(rp) {
            assert_eq!(
                (p.session_id, p.max_load_g, p.volume_g, p.est_1rm_g, p.best_reps, p.sets),
                (
                    q["session_id"].as_i64().unwrap(),
                    q["max_load_g"].as_i64().unwrap(),
                    q["volume_g"].as_i64().unwrap(),
                    q["est_1rm_g"].as_i64().unwrap(),
                    q["best_reps"].as_i64().unwrap(),
                    q["sets"].as_i64().unwrap()
                )
            );
        }
    }

    let m = &r["month_report"];
    let rep = db.month_report(m["year"].as_i64().unwrap() as i32, m["month"].as_u64().unwrap() as u32).unwrap();
    assert_eq!(
        (rep.sessions, rep.days_trained, rep.distinct_exercises, rep.sets, rep.volume_g),
        (
            m["sessions"].as_i64().unwrap(),
            m["days_trained"].as_i64().unwrap(),
            m["distinct_exercises"].as_i64().unwrap(),
            m["sets"].as_i64().unwrap(),
            m["volume_g"].as_i64().unwrap()
        )
    );
    let muscles: Vec<(String, i64)> = m["muscles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x[0].as_str().unwrap().into(), x[1].as_i64().unwrap()))
        .collect();
    assert_eq!(rep.muscles, muscles);
}

#[test]
fn opens_and_migrates_the_0_9_1_database_with_the_same_numbers() {
    let r = reference();
    assert_eq!(r["schema_version"].as_i64(), Some(7));
    let dir = tempfile::tempdir().unwrap();
    let path = copy_db(dir.path());
    let db = Db::open(&path).unwrap();
    assert_eq!(schema_version(&db.conn).unwrap(), SCHEMA_VERSION);
    assert!(db.integrity_ok().unwrap());
    // Cópia de segurança automática antes de migrar (regra do projeto).
    assert!(dir.path().join("workout.pre-migration-v7.db").exists());
    assert_same_numbers(&db, &r);
}

#[test]
fn restores_0_9_1_backups_with_and_without_password() {
    let r = reference();
    for (file, password) in [("backup-0.9.1.zip", None), ("backup-0.9.1-senha.zip", Some("1234"))] {
        let dir = tempfile::tempdir().unwrap();
        let work = dir.path().join("tmp");
        std::fs::create_dir_all(&work).unwrap();
        let mut db = Db::open(&dir.path().join("workout.db")).unwrap();
        let zip = Path::new(FIX).join(file);
        if password.is_some() {
            assert!(validate_backup(&zip, &work, None).is_err(), "{file}: sem senha não abre");
            assert!(validate_backup(&zip, &work, Some("errada")).is_err(), "{file}: senha errada não abre");
        }
        let v = validate_backup(&zip, &work, password).unwrap();
        assert_eq!(v.manifest.app_version, "0.9.1");
        assert_eq!(v.manifest.schema_version, 7);
        db.restore_from(v).unwrap();
        assert_eq!(schema_version(&db.conn).unwrap(), SCHEMA_VERSION);
        assert_same_numbers(&db, &r);
    }
}
