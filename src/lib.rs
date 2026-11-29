//! EMPETO — organizador pessoal de treinos, offline-first.
//!
//! Arquitetura (seção 3.2 da documentação):
//! - `domain`        entidades, regras e cálculos (inclui o cronômetro)
//! - `persistence`   SQLite, migrações versionadas, preferências
//! - `training`      fichas, exercícios, sessões em andamento
//! - `history`       sessões concluídas e evolução
//! - `calendar`      datas, planejado × realizado
//! - `import_export` XLSX, backup, ICS
//! - `application`   casos de uso/preferências
//! - `format`        textos de carga/data/duração exibidos (iguais na interface Slint e na Kotlin)
//!
//! Este crate (`empeto-core`) não depende de interface: a versão Slint está em `crates/empeto-slint` e a
//! fachada para Kotlin (UniFFI) em `crates/empeto-ffi`.

#[macro_use]
pub mod i18n;
pub mod application;
pub mod calendar;
pub mod domain;
pub mod exercise_media;
pub mod history;
pub mod import_export;
pub mod persistence;
pub mod training;
pub mod updater;
pub mod format;
pub mod theme;
