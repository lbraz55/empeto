package com.academialuis.empeto.ui

import android.os.Build
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.academialuis.empeto.R
import uniffi.empeto_ffi.AccentKind
import uniffi.empeto_ffi.CardStyle
import uniffi.empeto_ffi.ContrastLevel
import uniffi.empeto_ffi.Motion
import uniffi.empeto_ffi.PaletteColor
import uniffi.empeto_ffi.ThemeBase
import uniffi.empeto_ffi.ThemeView
import uniffi.empeto_ffi.UiPrefs

/** Configurações básicas (M2): aparência, idioma, tamanho do texto e animações. Tudo aplicado em tempo real. */
@Composable
fun SettingsScreen(
    theme: ThemeView,
    ui: UiPrefs,
    palettes: List<PaletteColor>,
    onTheme: ((ThemeView) -> ThemeView) -> Unit,
    onResetTheme: () -> Unit,
    onUi: ((UiPrefs) -> UiPrefs) -> Unit,
) {
    val dark = isDark(theme.base, isSystemInDarkTheme())
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Section(R.string.appearance) {
            Choice(
                R.string.theme_base,
                listOf(ThemeBase.SYSTEM to R.string.follow_system, ThemeBase.LIGHT to R.string.base_light,
                    ThemeBase.DARK to R.string.base_dark, ThemeBase.AMOLED to R.string.base_amoled),
                theme.base,
            ) { v -> onTheme { it.copy(base = v) } }

            Label(R.string.accent)
            FlowRow3 {
                FilterChip(
                    selected = theme.accentSource == AccentKind.MONO,
                    onClick = { onTheme { it.copy(accentSource = AccentKind.MONO, accentSeed = null) } },
                    label = { Text(stringResource(R.string.accent_mono)) },
                )
                if (Build.VERSION.SDK_INT >= 31) {
                    FilterChip(
                        selected = theme.accentSource == AccentKind.WALLPAPER,
                        onClick = { onTheme { it.copy(accentSource = AccentKind.WALLPAPER, accentSeed = it.accentSeed ?: palettes.firstOrNull()?.seed) } },
                        label = { Text(stringResource(R.string.accent_wallpaper)) },
                    )
                }
            }
            FlowRow3 {
                palettes.forEach { p ->
                    val selected = theme.accentSource == AccentKind.PALETTE && theme.accentSeed == p.seed
                    Box(
                        Modifier.size(40.dp)
                            .background(hexColor(if (dark) p.dark else p.light), CircleShape)
                            .border(if (selected) 3.dp else 0.dp, MaterialTheme.colorScheme.onSurface, CircleShape)
                            .semantics { contentDescription = p.name; this.selected = selected }
                            .clickable { onTheme { it.copy(accentSource = AccentKind.PALETTE, accentSeed = p.seed) } },
                    )
                }
            }

            Choice(
                R.string.contrast,
                listOf(ContrastLevel.NORMAL to R.string.contrast_normal, ContrastLevel.HIGH to R.string.contrast_high,
                    ContrastLevel.SYSTEM to R.string.follow_system),
                theme.contrast,
            ) { v -> onTheme { it.copy(contrast = v) } }

            // O arraste só atualiza a prévia local; o tema é gravado ao soltar.
            var corners by remember(theme.cornerDp) { mutableFloatStateOf(theme.cornerDp.toFloat()) }
            Label(R.string.corners, stringResource(R.string.corners_value, corners.toInt()))
            Slider(
                value = corners,
                onValueChange = { corners = it },
                onValueChangeFinished = { onTheme { it.copy(cornerDp = corners.toInt().toUInt()) } },
                valueRange = 0f..28f,
                steps = 6, // de 4 em 4 dp
            )

            Choice(
                R.string.cards,
                listOf(CardStyle.FILLED to R.string.card_filled, CardStyle.OUTLINED to R.string.card_outlined,
                    CardStyle.ELEVATED to R.string.card_elevated, CardStyle.GLASS to R.string.card_glass),
                theme.card,
            ) { v -> onTheme { it.copy(card = v) } }

            EmpetoCard(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(16.dp)) {
                    Text(stringResource(R.string.preview_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.preview_text), color = MaterialTheme.colorScheme.primary)
                }
            }
            OutlinedButton(onClick = onResetTheme) { Text(stringResource(R.string.reset_default)) }
        }

        Section(R.string.language) {
            Choice(
                null,
                listOf("system" to R.string.follow_system, "pt-BR" to R.string.lang_pt, "en" to R.string.lang_en, "es" to R.string.lang_es),
                ui.language,
            ) { v -> onUi { it.copy(language = v) } }
        }

        Section(R.string.text_size) {
            Choice(
                null,
                listOf(0 to R.string.size_small, 1 to R.string.size_medium, 2 to R.string.size_large, 3 to R.string.size_xlarge),
                ui.textSize.toInt(),
            ) { v -> onUi { it.copy(textSize = v.toUByte()) } }
        }

        Section(R.string.animations) {
            Choice(
                null,
                listOf(Motion.SYSTEM to R.string.follow_system, Motion.NORMAL to R.string.motion_normal,
                    Motion.REDUCED to R.string.motion_reduced, Motion.OFF to R.string.motion_off),
                ui.motion,
            ) { v -> onUi { it.copy(motion = v) } }
        }
    }
}

@Composable
private fun Section(title: Int, content: @Composable () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(title), style = MaterialTheme.typography.titleLarge)
        content()
    }
}

@Composable
private fun Label(text: Int, value: String = "") {
    Text(
        if (value.isEmpty()) stringResource(text) else "${stringResource(text)} · $value",
        style = MaterialTheme.typography.titleSmall,
    )
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FlowRow3(content: @Composable () -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) { content() }
}

@Composable
private fun <T> Choice(title: Int?, options: List<Pair<T, Int>>, selected: T, onSelect: (T) -> Unit) {
    if (title != null) Label(title)
    FlowRow3 {
        options.forEach { (v, label) ->
            FilterChip(selected = v == selected, onClick = { onSelect(v) }, label = { Text(stringResource(label)) })
        }
    }
}
