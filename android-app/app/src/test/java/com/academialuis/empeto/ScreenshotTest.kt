package com.academialuis.empeto

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import com.academialuis.empeto.ui.DefaultTheme
import com.academialuis.empeto.ui.DefaultUiPrefs
import com.academialuis.empeto.ui.EmpetoTheme
import com.academialuis.empeto.ui.PlansScreen
import com.academialuis.empeto.ui.SettingsScreen
import com.github.takahirom.roborazzi.captureRoboImage
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.empeto_ffi.AccentKind
import uniffi.empeto_ffi.CardStyle
import uniffi.empeto_ffi.ContrastLevel
import uniffi.empeto_ffi.PaletteColor
import uniffi.empeto_ffi.PlanRow
import uniffi.empeto_ffi.ThemeBase
import uniffi.empeto_ffi.ThemeView

/**
 * Capturas de referência da M2 (PNGs em build/outputs/roborazzi; o CI publica como artefato). Cobrem as bases
 * claro/escuro/AMOLED, destaque de paleta, contraste alto, cartões e os três idiomas com texto grande.
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "pt-rBR-w360dp-h780dp-xhdpi")
class ScreenshotTest {
    // Dados fixos para a imagem não depender do núcleo: cores calculadas com o algoritmo de src/theme.rs.
    private val palettes = listOf(
        PaletteColor("blue", "Azul", "#2563EB", "#2563EB", "#467AEE"),
        PaletteColor("green", "Verde", "#16A34A", "#12823B", "#16A34A"),
        PaletteColor("purple", "Roxo", "#7C3AED", "#7C3AED", "#9661F1"),
    )
    private val plans = listOf(
        PlanRow(1, "Hipertrofia ABC", "3 dia(s) · 10 exercício(s) · Seg, Ter, Qua, Qui, Sex", true, false),
        PlanRow(2, "Full body (sequência)", "2 dia(s) · 2 exercício(s) · Sequência A → B", true, false),
    )
    private val blue = DefaultTheme.copy(accentSource = AccentKind.PALETTE, accentSeed = "#2563EB", accentLight = "#2563EB", accentDark = "#467AEE")

    private fun shot(name: String, theme: ThemeView, textSize: Int = 1, content: @Composable () -> Unit) {
        val ui = DefaultUiPrefs.copy(textSize = textSize.toUByte(), textMultiplier = listOf(0.9f, 1f, 1.2f, 1.4f)[textSize])
        captureRoboImage("build/outputs/roborazzi/$name.png") {
            EmpetoTheme(theme, ui) {
                // Como no app: o Scaffold dá fundo e cor de texto (onBackground) às telas.
                Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) { content() }
            }
        }
    }

    private fun settings(theme: ThemeView) = @Composable {
        SettingsScreen(theme, DefaultUiPrefs, palettes, {}, {}, {})
    }

    @Test
    fun settingsLightMono() = shot("settings-light-mono", DefaultTheme.copy(base = ThemeBase.LIGHT), content = settings(DefaultTheme.copy(base = ThemeBase.LIGHT)))

    @Test
    fun settingsDarkBlue() = blue.copy(base = ThemeBase.DARK).let { shot("settings-dark-blue", it, content = settings(it)) }

    @Test
    fun plansAmoledOutlined() = blue.copy(base = ThemeBase.AMOLED, card = CardStyle.OUTLINED, cornerDp = 4u)
        .let { shot("plans-amoled-outlined", it) { PlansScreen(plans) {} } }

    @Test
    fun plansLightHighContrastElevated() = DefaultTheme.copy(base = ThemeBase.LIGHT, contrast = ContrastLevel.HIGH, card = CardStyle.ELEVATED, cornerDp = 24u)
        .let { shot("plans-light-high-contrast", it) { PlansScreen(plans) {} } }

    @Test
    @Config(qualifiers = "en-w360dp-h780dp-xhdpi")
    fun settingsEnglishExtraLarge() {
        shot("settings-en-xlarge", DefaultTheme.copy(base = ThemeBase.LIGHT), textSize = 3, content = settings(DefaultTheme.copy(base = ThemeBase.LIGHT)))
    }

    @Test
    @Config(qualifiers = "es-w360dp-h780dp-xhdpi")
    fun settingsSpanishDark() {
        DefaultTheme.copy(base = ThemeBase.DARK).let { shot("settings-es-dark", it, content = settings(it)) }
    }
}
