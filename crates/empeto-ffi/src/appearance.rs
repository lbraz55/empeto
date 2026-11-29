//! Aparência e preferências de interface (M2): tema tipado, paletas, idioma, tamanho do texto e animações.
//!
//! O tema continua sendo um `ThemeSpec` no núcleo (validado, salvo em `theme.current`, com `ui.theme` em
//! sincronia para a versão Slint). Aqui ele vira um record com as cores já resolvidas para o modo claro e o
//! escuro (`accent_light`/`accent_dark`), sempre legíveis sobre o fundo da base.

use crate::{CoreError, EmpetoCore};
use empeto_core::application::prefs::{AnimMode, Prefs};
use empeto_core::i18n::tr;
use empeto_core::theme::{self, AccentSource, Base, Card, Contrast, Font, ThemeSpec, TimerStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ThemeBase {
    System,
    Light,
    Dark,
    Amoled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AccentKind {
    Mono,
    Palette,
    Custom,
    Wallpaper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ContrastLevel {
    Normal,
    High,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CardStyle {
    Filled,
    Outlined,
    Elevated,
    Glass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FontChoice {
    System,
    Atkinson,
    Inter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TimerLook {
    Ring,
    Number,
    Bar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Motion {
    System,
    Normal,
    Reduced,
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ThemeView {
    pub name: String,
    pub base: ThemeBase,
    pub accent_source: AccentKind,
    /// Cor escolhida (`#RRGGBB`); ausente no monocromático.
    pub accent_seed: Option<String>,
    /// Cor de destaque a usar no modo claro / escuro (calculadas pelo núcleo; ignoradas em `set_theme`).
    pub accent_light: String,
    pub accent_dark: String,
    pub contrast: ContrastLevel,
    /// 0 (quadrado) a 28.
    pub corner_dp: u32,
    pub card: CardStyle,
    pub font: FontChoice,
    pub timer: TimerLook,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PaletteColor {
    pub id: String,
    /// Nome no idioma atual.
    pub name: String,
    pub seed: String,
    pub light: String,
    pub dark: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct UiPrefs {
    /// "system", "pt-BR", "en" ou "es".
    pub language: String,
    /// 0 Pequena · 1 Média · 2 Grande · 3 Extragrande.
    pub text_size: u8,
    /// Multiplicador do tamanho do texto (aplicado sobre a escala de fonte do Android).
    pub text_multiplier: f32,
    pub motion: Motion,
    /// 0 lenta · 1 normal · 2 rápida.
    pub motion_speed: u8,
}

/// Mesmos fatores da versão Slint (`ui/themes/tokens.slint`).
pub fn text_multiplier(size: u8) -> f32 {
    match size {
        0 => 0.9,
        2 => 1.2,
        3 => 1.4,
        _ => 1.0,
    }
}

fn view(t: &ThemeSpec) -> ThemeView {
    ThemeView {
        name: t.name.clone(),
        base: match t.base {
            Base::System => ThemeBase::System,
            Base::Light => ThemeBase::Light,
            Base::Dark => ThemeBase::Dark,
            Base::Amoled => ThemeBase::Amoled,
        },
        accent_source: match t.accent.source {
            AccentSource::Mono => AccentKind::Mono,
            AccentSource::Palette => AccentKind::Palette,
            AccentSource::Custom => AccentKind::Custom,
            AccentSource::Wallpaper => AccentKind::Wallpaper,
        },
        accent_seed: t.accent.color.clone(),
        accent_light: theme::to_hex(theme::accent_on(t, false)),
        accent_dark: theme::to_hex(theme::accent_on(t, true)),
        contrast: match t.contrast {
            Contrast::Normal => ContrastLevel::Normal,
            Contrast::High => ContrastLevel::High,
            Contrast::System => ContrastLevel::System,
        },
        corner_dp: t.corner_dp,
        card: match t.card {
            Card::Filled => CardStyle::Filled,
            Card::Outlined => CardStyle::Outlined,
            Card::Elevated => CardStyle::Elevated,
            Card::Glass => CardStyle::Glass,
        },
        font: match t.font {
            Font::System => FontChoice::System,
            Font::Atkinson => FontChoice::Atkinson,
            Font::Inter => FontChoice::Inter,
        },
        timer: match t.timer {
            TimerStyle::Ring => TimerLook::Ring,
            TimerStyle::Number => TimerLook::Number,
            TimerStyle::Bar => TimerLook::Bar,
        },
    }
}

/// Aplica os campos do record sobre o tema atual (fundo, Home e ícone ficam como estão até a M6).
fn apply(mut t: ThemeSpec, v: ThemeView) -> ThemeSpec {
    t.name = v.name;
    t.base = match v.base {
        ThemeBase::System => Base::System,
        ThemeBase::Light => Base::Light,
        ThemeBase::Dark => Base::Dark,
        ThemeBase::Amoled => Base::Amoled,
    };
    t.accent.source = match v.accent_source {
        AccentKind::Mono => AccentSource::Mono,
        AccentKind::Palette => AccentSource::Palette,
        AccentKind::Custom => AccentSource::Custom,
        AccentKind::Wallpaper => AccentSource::Wallpaper,
    };
    t.accent.color = v.accent_seed;
    t.contrast = match v.contrast {
        ContrastLevel::Normal => Contrast::Normal,
        ContrastLevel::High => Contrast::High,
        ContrastLevel::System => Contrast::System,
    };
    t.corner_dp = v.corner_dp;
    t.card = match v.card {
        CardStyle::Filled => Card::Filled,
        CardStyle::Outlined => Card::Outlined,
        CardStyle::Elevated => Card::Elevated,
        CardStyle::Glass => Card::Glass,
    };
    t.font = match v.font {
        FontChoice::System => Font::System,
        FontChoice::Atkinson => Font::Atkinson,
        FontChoice::Inter => Font::Inter,
    };
    t.timer = match v.timer {
        TimerLook::Ring => TimerStyle::Ring,
        TimerLook::Number => TimerStyle::Number,
        TimerLook::Bar => TimerStyle::Bar,
    };
    t
}

#[uniffi::export]
impl EmpetoCore {
    pub fn theme(&self) -> Result<ThemeView, CoreError> {
        Ok(view(&theme::current(&self.lock())?))
    }

    /// Valida e grava o tema; devolve o que deve ser aplicado (cantos limitados, cores normalizadas e
    /// destaque legível calculado).
    pub fn set_theme(&self, v: ThemeView) -> Result<ThemeView, CoreError> {
        let db = self.lock();
        let t = apply(theme::current(&db)?, v);
        Ok(view(&theme::set_current(&db, t)?))
    }

    /// "Restaurar padrão" do tema.
    pub fn reset_theme(&self) -> Result<ThemeView, CoreError> {
        Ok(view(&theme::reset_current(&self.lock())?))
    }

    /// Conteúdo do arquivo `.empetotheme` do tema atual (a foto de fundo não vai junto).
    pub fn export_theme_file(&self) -> Result<String, CoreError> {
        Ok(theme::export_json(&theme::current(&self.lock())?))
    }

    /// Valida um `.empetotheme` e devolve o tema, **sem** aplicar (a interface mostra a prévia e chama `set_theme`).
    pub fn import_theme_file(&self, json: String) -> Result<ThemeView, CoreError> {
        Ok(view(&theme::import_json(&json)?))
    }

    pub fn palettes(&self) -> Vec<PaletteColor> {
        theme::PALETTES
            .iter()
            .map(|(id, name, seed)| {
                let c = theme::parse_hex(seed).unwrap_or(theme::Rgb(0, 0, 0));
                PaletteColor {
                    id: id.to_string(),
                    name: tr(name).to_string(),
                    seed: seed.to_string(),
                    light: theme::to_hex(theme::readable_on(c, theme::BG_LIGHT, theme::MIN_TEXT_CONTRAST)),
                    dark: theme::to_hex(theme::readable_on(c, theme::BG_DARK, theme::MIN_TEXT_CONTRAST)),
                }
            })
            .collect()
    }

    pub fn ui_prefs(&self) -> Result<UiPrefs, CoreError> {
        let p = Prefs::load(&self.lock())?;
        let size = p.text_size.clamp(0, 3) as u8;
        Ok(UiPrefs {
            language: p.language,
            text_size: size,
            text_multiplier: text_multiplier(size),
            motion: match p.anim_mode {
                AnimMode::System => Motion::System,
                AnimMode::Normal => Motion::Normal,
                AnimMode::Reduced => Motion::Reduced,
                AnimMode::Off => Motion::Off,
            },
            motion_speed: p.anim_speed.clamp(0, 2) as u8,
        })
    }

    /// Grava idioma, texto e animações (as mesmas chaves da versão Slint) e aplica o idioma no núcleo.
    pub fn set_ui_prefs(&self, v: UiPrefs) -> Result<UiPrefs, CoreError> {
        if !["system", "pt-BR", "en", "es"].contains(&v.language.as_str()) {
            return Err(CoreError::Validation { message: tr("Idioma indisponível.").to_string() });
        }
        {
            let db = self.lock();
            let mut p = Prefs::load(&db)?;
            p.language = v.language;
            p.text_size = v.text_size.min(3) as i32;
            p.anim_mode = match v.motion {
                Motion::System => AnimMode::System,
                Motion::Normal => AnimMode::Normal,
                Motion::Reduced => AnimMode::Reduced,
                Motion::Off => AnimMode::Off,
            };
            p.anim_speed = v.motion_speed.min(2) as i32;
            p.save(&db)?;
        }
        self.apply_language();
        self.ui_prefs()
    }
}
