//! Formatação de textos para a interface. Usada pela versão Slint e pela fachada Kotlin, para os mesmos dados
//! virarem exatamente os mesmos textos nas duas interfaces.

use crate::calendar::{date_long, local_date_of, local_time_of, weekday_index};
use crate::domain::{
    format_duration_s, format_load, format_load_unit, format_reps, weekdays_text, Id, LoadUnit, PlanFull, ScheduleType,
    SessionFull, SetKind, SubstitutionType, Target, WEEKDAY_SHORT,
};
use std::collections::HashMap;
use crate::history::{HistoryExercise, SessionSummary};
use crate::i18n::tr;
use chrono::{Datelike, NaiveDate};

pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn fmt_minutes(ms: i64) -> String {
    let m = (ms / 60_000).max(0);
    if m >= 60 {
        trf!("{}h{:02}", m / 60, m % 60)
    } else {
        trf!("{} min", m)
    }
}

pub fn fmt_dm(d: NaiveDate) -> String {
    format!("{:02}/{:02}", d.day(), d.month())
}

pub fn fmt_date_short(ms: i64) -> String {
    let d = local_date_of(ms);
    format!("{:02}/{:02}/{}", d.day(), d.month(), d.year())
}

/// "seg, 18/11/2026 · 07:30"
pub fn fmt_date_time(ms: i64) -> String {
    let d = local_date_of(ms);
    format!(
        "{}, {:02}/{:02}/{} · {}",
        crate::i18n::lower_name(tr(WEEKDAY_SHORT[weekday_index(d) as usize])),
        d.day(),
        d.month(),
        d.year(),
        local_time_of(ms)
    )
}

/// Inteiro com separador de milhar (1.234.567).
pub fn fmt_int(v: i64) -> String {
    let s = v.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(if crate::i18n::decimal_sep() == '.' { ',' } else { '.' });
        }
        out.push(ch);
    }
    if v < 0 {
        format!("-{}", out)
    } else {
        out
    }
}

/// Volume (gramas × reps) na unidade escolhida, arredondado.
pub fn fmt_volume(g_reps: i64, unit: LoadUnit) -> String {
    let v = match unit {
        LoadUnit::Kg => g_reps as f64 / 1000.0,
        LoadUnit::Lb => g_reps as f64 / crate::domain::GRAMS_PER_LB,
    };
    if v < 100.0 {
        format!("{} {}", format_load((v * 1000.0) as i64, LoadUnit::Kg), unit.as_str())
    } else {
        format!("{} {}", fmt_int(v.round() as i64), unit.as_str())
    }
}

/// Linha de ficha: "3 dia(s) · 10 exercício(s) · seg, qua, sex" ou "… · Sequência A → B".
pub fn plan_subtitle(p: &PlanFull) -> String {
    let n: usize = p.days.iter().map(|d| d.exercises.len()).sum();
    let org = match p.plan.schedule_type {
        ScheduleType::Weekday => {
            let mask = p.days.iter().fold(0u8, |m, d| m | d.day.weekdays);
            if mask == 0 {
                tr("Dias da semana").to_string()
            } else {
                weekdays_text(mask)
            }
        }
        ScheduleType::Sequence => {
            trf!("Sequência {}", p.days.iter().map(|d| d.day.name.clone()).collect::<Vec<_>>().join(" → "))
        }
    };
    trf!("{} dia(s) · {} exercício(s) · {}", p.days.len(), n, org)
}

/// Alvo de um exercício da ficha: "4 × 8–12 · 40 kg · descanso 1:30".
pub fn target_text(t: &Target, rest: i64, unit: LoadUnit) -> String {
    let mut s = trf!("{} × {}", t.sets, format_reps(t.reps_min, t.reps_max));
    if t.load_g > 0 {
        s.push_str(&format!(" · {}", format_load_unit(t.load_g, unit)));
    }
    if rest > 0 {
        s.push_str(&trf!(" · descanso {}", format_duration_s(rest)));
    }
    s
}

/// Título de uma sessão concluída: "Ficha — Dia".
pub fn session_title(s: &SessionSummary) -> String {
    format!("{} — {}", s.plan_name, s.schedule_name)
}

/// Data de uma sessão na lista do histórico: "Seg, 18/11/2026 · 07:30".
pub fn session_date(s: &SessionSummary) -> String {
    capitalize(&fmt_date_time(s.started_at))
}

/// "4 exercício(s) · 13 série(s) · volume 5.796 kg · 45 min".
pub fn session_subtitle(s: &SessionSummary, unit: LoadUnit) -> String {
    trf!(
        "{} exercício(s) · {} série(s) · volume {}{}",
        s.exercises,
        s.sets,
        fmt_volume(s.volume_g, unit),
        s.ended_at.map(|e| format!(" · {}", fmt_minutes(e - s.started_at))).unwrap_or_default()
    )
}

/// "3 sessão(ões) · última em 18/11/2026".
pub fn history_exercise_detail(h: &HistoryExercise) -> String {
    trf!("{} sessão(ões) · última em {}", h.sessions, fmt_date_short(h.last_at))
}

/// Detalhe de uma sessão (histórico), já em texto. Mesmo resultado na Slint e no Kotlin.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionDetailText {
    pub title: String,
    /// "Segunda-feira, 18 de novembro · 07:30–08:15 (45 min)".
    pub when: String,
    /// "13 série(s) · volume 5.796 kg · treino: bom".
    pub summary: String,
    pub notes: String,
    pub exercises: Vec<SessionExerciseText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionExerciseText {
    pub title: String,
    pub subtitle: String,
    /// Vazio, ou "Substituiu X (só nesta sessão)".
    pub badge: String,
    /// Uma linha por série: "Série 1: 40 kg × 10 · RPE 8  (plan. 40 kg × 8–12) · descanso 1:30".
    pub lines: Vec<String>,
    pub notes: String,
}

/// RPE com meio ponto no separador decimal do idioma ("8" ou "8,5").
pub fn fmt_rpe(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{:.1}", v).replace('.', &crate::i18n::decimal_sep().to_string())
    }
}

pub fn session_detail(f: &SessionFull, unit: LoadUnit) -> SessionDetailText {
    // Intervalos entre séries (inclui execução) a partir dos horários de conclusão.
    let mut times: Vec<(Id, i64)> =
        f.exercises.iter().flat_map(|e| e.sets.iter().filter_map(|s| s.completed_at.map(|t| (s.id, t)))).collect();
    times.sort_by_key(|x| x.1);
    let mut interval: HashMap<Id, i64> = HashMap::new();
    for w in times.windows(2) {
        interval.insert(w[1].0, (w[1].1 - w[0].1) / 1000);
    }
    let exercises = f
        .exercises
        .iter()
        .map(|e| {
            let badge = match e.substitution {
                SubstitutionType::None => String::new(),
                SubstitutionType::Temporary => trf!("Substituiu {} (só nesta sessão)", e.original_name),
                SubstitutionType::Permanent => trf!("Substituiu {} (permanente)", e.original_name),
            };
            let mut lines: Vec<String> = e
                .sets
                .iter()
                .map(|s| {
                    let actual = match (s.actual_load_g, s.actual_reps) {
                        (Some(l), Some(r)) => trf!("{} × {}", format_load_unit(l, unit), r),
                        _ => tr("não registrada").to_string(),
                    };
                    let rest = match s.rest_taken_s {
                        Some(secs) => trf!(" · descanso {}", format_duration_s(secs)),
                        None => interval.get(&s.id).map(|secs| trf!(" · intervalo {}", format_duration_s(*secs))).unwrap_or_default(),
                    };
                    trf!(
                        "Série {}{}: {}  (plan. {}{}){}",
                        s.set_number,
                        if s.kind == SetKind::Normal { String::new() } else { format!(" [{}]", s.kind.label()) },
                        format!(
                            "{}{}{}",
                            actual,
                            s.rpe.map(|r| format!(" · RPE {}", fmt_rpe(r))).unwrap_or_default(),
                            s.rir.map(|r| format!(" · RIR {}", r)).unwrap_or_default()
                        ),
                        if s.planned_load_g > 0 { trf!("{} × ", format_load_unit(s.planned_load_g, unit)) } else { String::new() },
                        format_reps(s.planned_reps_min, s.planned_reps_max),
                        rest
                    )
                })
                .collect();
            if lines.is_empty() {
                lines.push(tr("Não realizado nesta sessão.").to_string());
            }
            SessionExerciseText {
                title: e.performed_name.clone(),
                subtitle: format!(
                    "{}{}{}",
                    e.muscle_focus,
                    if e.exercise_type.is_empty() { String::new() } else { format!(" · {}", e.exercise_type) },
                    if e.rest_seconds > 0 { trf!(" · descanso planejado {}", format_duration_s(e.rest_seconds)) } else { String::new() }
                ),
                badge,
                lines,
                notes: e.notes.clone(),
            }
        })
        .collect();
    let when = match f.session.ended_at {
        Some(end) => format!(
            "{} · {}–{} ({})",
            capitalize(&date_long(local_date_of(f.session.started_at))),
            local_time_of(f.session.started_at),
            local_time_of(end),
            fmt_minutes(end - f.session.started_at)
        ),
        None => trf!("{} · em andamento", capitalize(&date_long(local_date_of(f.session.started_at)))),
    };
    let mut summary = trf!("{} série(s) · volume {}", f.completed_sets(), fmt_volume(f.volume_g(), unit));
    if let Some(fl) = f.session.feeling {
        summary.push_str(&trf!(" · treino: {}", crate::history::analytics::feeling_label(fl)));
    }
    SessionDetailText {
        title: format!("{} — {}", f.session.plan_name, f.session.schedule_name),
        when,
        summary,
        notes: f.session.notes.clone(),
        exercises,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_and_paths() {
        assert_eq!(fmt_int(1234567), "1.234.567");
        assert_eq!(fmt_int(999), "999");
        assert_eq!(fmt_minutes(75 * 60_000), "1h15");
    }
}
