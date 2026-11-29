//! Leitura (M1): fichas, biblioteca, histórico, detalhe da sessão, evolução, relatório mensal, diário e busca.
//!
//! Cada item traz os valores crus (gramas, milissegundos) **e** os textos prontos, montados por
//! `empeto_core::format` — as mesmas funções da versão Slint — para os números e frases saírem idênticos.

use crate::{CoreError, EmpetoCore};
use empeto_core::application::prefs::Prefs;
use empeto_core::application::search::{search, HitKind};
use empeto_core::domain::{now_ms, weekdays_text, LoadUnit, ScheduleType};
use empeto_core::exercise_media;
use empeto_core::format;
use empeto_core::history::analytics::feeling_label;
use empeto_core::training::ExerciseFilter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Schedule {
    Weekday,
    Sequence,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PlanRow {
    pub id: i64,
    pub name: String,
    /// "3 dia(s) · 10 exercício(s) · seg, qua, sex".
    pub subtitle: String,
    pub active: bool,
    pub favorite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PlanExerciseRow {
    pub id: i64,
    pub exercise_id: i64,
    pub name: String,
    pub muscle: String,
    pub sets: i64,
    pub reps_min: i64,
    pub reps_max: i64,
    pub load_g: i64,
    pub rest_seconds: i64,
    /// "4 × 8–12 · 40 kg · descanso 1:30".
    pub target: String,
    /// Exercícios consecutivos com a mesma etiqueta formam supersérie/circuito.
    pub group_tag: String,
    pub notes: String,
    /// Id da ilustração (assets/exercises/<id>.svg).
    pub illustration: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PlanDayView {
    pub id: i64,
    pub name: String,
    /// Bit 0 = segunda … bit 6 = domingo.
    pub weekdays: u8,
    pub weekdays_text: String,
    pub exercises: Vec<PlanExerciseRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PlanDetail {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub schedule: Schedule,
    pub subtitle: String,
    pub active: bool,
    pub favorite: bool,
    pub days: Vec<PlanDayView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct ExerciseQuery {
    /// Busca sem acentos em nome, grupo, tipo, equipamento, padrão e técnica.
    pub text: String,
    pub muscle: String,
    pub equipment: String,
    pub favorites_only: bool,
    pub archived_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ExerciseRow {
    pub id: i64,
    pub name: String,
    pub muscle: String,
    pub exercise_type: String,
    pub equipment: String,
    pub movement_pattern: String,
    pub favorite: bool,
    pub archived: bool,
    pub custom: bool,
    pub illustration: String,
    pub video_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ExercisePage {
    pub items: Vec<ExerciseRow>,
    /// Total que satisfaz o filtro (para "carregar mais").
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SessionRow {
    pub id: i64,
    pub started_at_ms: i64,
    pub duration_ms: Option<i64>,
    pub exercises: i64,
    pub sets: i64,
    pub volume_g: i64,
    /// "Seg, 18/11/2026 · 07:30".
    pub date: String,
    /// "Ficha — Dia".
    pub title: String,
    /// "4 exercício(s) · 13 série(s) · volume 5.796 kg · 45 min".
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HistoryPage {
    /// Sessões concluídas no total (a lista vem paginada).
    pub total: i64,
    pub items: Vec<SessionRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SessionExerciseView {
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub lines: Vec<String>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SessionDetail {
    pub id: i64,
    pub title: String,
    pub when: String,
    pub summary: String,
    pub notes: String,
    pub exercises: Vec<SessionExerciseView>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct HistoryExerciseRow {
    /// Chave estável para `evolution` ("id:12" ou "name:Supino").
    pub key: String,
    pub name: String,
    pub sessions: i64,
    pub last_at_ms: i64,
    /// "3 sessão(ões) · última em 18/11/2026".
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Period {
    Days30,
    Days90,
    Year,
    All,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct EvolutionPoint {
    pub session_id: i64,
    pub started_at_ms: i64,
    pub max_load_g: i64,
    pub volume_g: i64,
    pub est_1rm_g: i64,
    pub best_reps: i64,
    pub sets: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NamedCount {
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MonthReport {
    pub year: i32,
    pub month: u32,
    pub sessions: i64,
    pub days_trained: i64,
    pub total_duration_ms: i64,
    pub avg_duration_ms: i64,
    pub distinct_exercises: i64,
    pub sets: i64,
    pub volume_g: i64,
    pub volume_text: String,
    pub avg_rpe: Option<f64>,
    pub avg_feeling: Option<f64>,
    /// Sessões por semana do mês; `name` = início da semana ("18/11").
    pub weeks: Vec<NamedCount>,
    /// Séries por grupo muscular, da maior para a menor.
    pub muscles: Vec<NamedCount>,
    pub records: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DiaryRow {
    pub session_id: i64,
    pub started_at_ms: i64,
    pub date: String,
    pub title: String,
    pub feeling: Option<i64>,
    pub feeling_label: String,
    pub notes: String,
    pub exercise_notes: Vec<NamedNote>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NamedNote {
    pub name: String,
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum HitType {
    Exercise,
    Plan,
    Session,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SearchHit {
    pub kind: HitType,
    /// "Exercício", "Ficha" ou "Sessão" no idioma atual.
    pub kind_label: String,
    pub id: i64,
    pub title: String,
    pub subtitle: String,
}

fn unit_of(db: &empeto_core::persistence::Db) -> LoadUnit {
    Prefs::load(db).map(|p| p.unit).unwrap_or(LoadUnit::Kg)
}

#[uniffi::export]
impl EmpetoCore {
    pub fn plans(&self) -> Result<Vec<PlanRow>, CoreError> {
        let db = self.lock();
        Ok(db
            .list_plans_full()?
            .iter()
            .map(|p| PlanRow {
                id: p.plan.id,
                name: p.plan.name.clone(),
                subtitle: format::plan_subtitle(p),
                active: p.plan.active,
                favorite: p.plan.favorite,
            })
            .collect())
    }

    pub fn plan(&self, id: i64) -> Result<PlanDetail, CoreError> {
        let db = self.lock();
        let unit = unit_of(&db);
        let p = db.get_plan_full(id)?;
        Ok(PlanDetail {
            id: p.plan.id,
            name: p.plan.name.clone(),
            description: p.plan.description.clone(),
            schedule: match p.plan.schedule_type {
                ScheduleType::Weekday => Schedule::Weekday,
                ScheduleType::Sequence => Schedule::Sequence,
            },
            subtitle: format::plan_subtitle(&p),
            active: p.plan.active,
            favorite: p.plan.favorite,
            days: p
                .days
                .iter()
                .map(|d| PlanDayView {
                    id: d.day.id,
                    name: d.day.name.clone(),
                    weekdays: d.day.weekdays,
                    weekdays_text: if d.day.weekdays == 0 { String::new() } else { weekdays_text(d.day.weekdays) },
                    exercises: d
                        .exercises
                        .iter()
                        .map(|e| PlanExerciseRow {
                            id: e.id,
                            exercise_id: e.exercise.id,
                            name: e.exercise.name.clone(),
                            muscle: e.exercise.muscle_focus.clone(),
                            sets: e.target.sets,
                            reps_min: e.target.reps_min,
                            reps_max: e.target.reps_max,
                            load_g: e.target.load_g,
                            rest_seconds: e.rest_seconds,
                            target: format::target_text(&e.target, e.rest_seconds, unit),
                            group_tag: e.group_tag.clone(),
                            notes: e.notes.clone(),
                            illustration: exercise_media::resolve(&e.exercise).to_string(),
                        })
                        .collect(),
                })
                .collect(),
        })
    }

    /// Biblioteca paginada: os `limit` primeiros que satisfazem o filtro, e o total.
    pub fn exercises(&self, query: ExerciseQuery, limit: u32) -> Result<ExercisePage, CoreError> {
        let filter = ExerciseFilter {
            text: query.text,
            muscle: query.muscle,
            equipment: query.equipment,
            favorites_only: query.favorites_only,
            archived_only: query.archived_only,
            ..Default::default()
        };
        let page = self.lock().list_exercises_page(&filter, limit as usize)?;
        Ok(ExercisePage {
            total: page.total as u64,
            items: page
                .items
                .into_iter()
                .map(|e| ExerciseRow {
                    illustration: exercise_media::resolve(&e).to_string(),
                    id: e.id,
                    name: e.name,
                    muscle: e.muscle_focus,
                    exercise_type: e.exercise_type,
                    equipment: e.equipment,
                    movement_pattern: e.movement_pattern,
                    favorite: e.favorite,
                    archived: e.archived,
                    custom: e.custom,
                    video_url: e.video_url,
                })
                .collect(),
        })
    }

    /// Sessões concluídas, da mais recente para a mais antiga (até `limit`; a 0.9.x carrega de 100 em 100).
    pub fn history(&self, limit: u32) -> Result<HistoryPage, CoreError> {
        let db = self.lock();
        let unit = unit_of(&db);
        Ok(HistoryPage {
            total: db.count_completed_sessions()?,
            items: db
                .list_session_summaries_limit(None, None, Some(limit as usize))?
                .iter()
                .map(|s| SessionRow {
                    id: s.id,
                    started_at_ms: s.started_at,
                    duration_ms: s.ended_at.map(|e| e - s.started_at),
                    exercises: s.exercises,
                    sets: s.sets,
                    volume_g: s.volume_g,
                    date: format::session_date(s),
                    title: format::session_title(s),
                    subtitle: format::session_subtitle(s, unit),
                })
                .collect(),
        })
    }

    pub fn session_detail(&self, id: i64) -> Result<SessionDetail, CoreError> {
        let db = self.lock();
        let d = format::session_detail(&db.get_session_full(id)?, unit_of(&db));
        Ok(SessionDetail {
            id,
            title: d.title,
            when: d.when,
            summary: d.summary,
            notes: d.notes,
            exercises: d
                .exercises
                .into_iter()
                .map(|e| SessionExerciseView { title: e.title, subtitle: e.subtitle, badge: e.badge, lines: e.lines, notes: e.notes })
                .collect(),
        })
    }

    pub fn history_exercises(&self) -> Result<Vec<HistoryExerciseRow>, CoreError> {
        Ok(self
            .lock()
            .history_exercises()?
            .iter()
            .map(|h| HistoryExerciseRow {
                key: h.key.clone(),
                name: h.name.clone(),
                sessions: h.sessions,
                last_at_ms: h.last_at,
                detail: format::history_exercise_detail(h),
            })
            .collect())
    }

    pub fn evolution(&self, key: String, period: Period) -> Result<Vec<EvolutionPoint>, CoreError> {
        const DAY: i64 = 86_400_000;
        let since = match period {
            Period::Days30 => Some(now_ms() - 30 * DAY),
            Period::Days90 => Some(now_ms() - 90 * DAY),
            Period::Year => Some(now_ms() - 365 * DAY),
            Period::All => None,
        };
        Ok(self
            .lock()
            .exercise_evolution(&key, since)?
            .into_iter()
            .map(|p| EvolutionPoint {
                session_id: p.session_id,
                started_at_ms: p.started_at,
                max_load_g: p.max_load_g,
                volume_g: p.volume_g,
                est_1rm_g: p.est_1rm_g,
                best_reps: p.best_reps,
                sets: p.sets,
            })
            .collect())
    }

    pub fn month_report(&self, year: i32, month: u32) -> Result<MonthReport, CoreError> {
        let db = self.lock();
        let unit = unit_of(&db);
        let r = db.month_report(year, month)?;
        Ok(MonthReport {
            year: r.year,
            month: r.month,
            sessions: r.sessions,
            days_trained: r.days_trained,
            total_duration_ms: r.total_duration_ms,
            avg_duration_ms: r.avg_duration_ms,
            distinct_exercises: r.distinct_exercises,
            sets: r.sets,
            volume_g: r.volume_g,
            volume_text: format::fmt_volume(r.volume_g, unit),
            avg_rpe: r.avg_rpe,
            avg_feeling: r.avg_feeling,
            weeks: r.weeks.iter().map(|(d, n)| NamedCount { name: format::fmt_dm(*d), count: *n }).collect(),
            muscles: r.muscles.into_iter().map(|(name, count)| NamedCount { name, count }).collect(),
            records: r.records.len() as i64,
        })
    }

    pub fn diary(&self, limit: u32) -> Result<Vec<DiaryRow>, CoreError> {
        Ok(self
            .lock()
            .diary(limit as usize)?
            .into_iter()
            .map(|d| DiaryRow {
                session_id: d.session_id,
                started_at_ms: d.started_at,
                date: format::capitalize(&format::fmt_date_time(d.started_at)),
                title: d.title,
                feeling: d.feeling,
                feeling_label: d.feeling.map(|f| feeling_label(f).to_string()).unwrap_or_default(),
                notes: d.notes,
                exercise_notes: d.exercise_notes.into_iter().map(|(name, notes)| NamedNote { name, notes }).collect(),
            })
            .collect())
    }

    /// Busca global (fichas, exercícios e sessões), sem diferenciar acentos.
    pub fn search(&self, query: String) -> Result<Vec<SearchHit>, CoreError> {
        Ok(search(&self.lock(), &query)?
            .into_iter()
            .map(|h| SearchHit {
                kind: match h.kind {
                    HitKind::Exercise => HitType::Exercise,
                    HitKind::Plan => HitType::Plan,
                    HitKind::Session => HitType::Session,
                },
                kind_label: h.kind.label().to_string(),
                id: h.id,
                title: h.title,
                subtitle: h.subtitle,
            })
            .collect())
    }
}
