package com.academialuis.empeto.ui

import android.app.UiModeManager
import android.content.Context
import android.os.Build
import android.provider.Settings
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import uniffi.empeto_ffi.AccentKind
import uniffi.empeto_ffi.CardStyle
import uniffi.empeto_ffi.ContrastLevel
import uniffi.empeto_ffi.Motion
import uniffi.empeto_ffi.ThemeBase
import uniffi.empeto_ffi.ThemeView
import uniffi.empeto_ffi.UiPrefs

/** Padrão EMPETO (monocromático, seguir o sistema), usado até o núcleo responder e nas prévias. */
val DefaultTheme = ThemeView(
    "EMPETO", ThemeBase.SYSTEM, AccentKind.MONO, null, "#000000", "#FFFFFF",
    ContrastLevel.NORMAL, 12u, CardStyle.FILLED, uniffi.empeto_ffi.FontChoice.SYSTEM, uniffi.empeto_ffi.TimerLook.RING,
)
val DefaultUiPrefs = UiPrefs("system", 1.toUByte(), 1.0f, Motion.SYSTEM, 1.toUByte())

/** Durações de animação já ajustadas por velocidade e modo; `enabled = false` = sem animação. */
data class MotionSpec(val enabled: Boolean, val scale: Float) {
    fun <T> spec(baseMs: Int): FiniteAnimationSpec<T> = if (enabled) tween((baseMs * scale).toInt()) else snap()
}

val LocalCardStyle = staticCompositionLocalOf { CardStyle.FILLED }
val LocalMotion = staticCompositionLocalOf { MotionSpec(true, 1f) }

fun hexColor(hex: String): Color = Color(android.graphics.Color.parseColor(hex))

/** Fundos de referência do núcleo (src/theme.rs): o destaque calculado lá é legível sobre eles. */
private val BgLight = Color(0xFFFFFFFF)
private val BgDark = Color(0xFF121212)
private val BgAmoled = Color(0xFF000000)

fun isDark(base: ThemeBase, systemDark: Boolean) = when (base) {
    ThemeBase.LIGHT -> false
    ThemeBase.DARK, ThemeBase.AMOLED -> true
    ThemeBase.SYSTEM -> systemDark
}

/** Esquema de cores a partir do tema do núcleo. Sem regra de negócio: as cores de destaque já vêm prontas. */
fun colorScheme(t: ThemeView, dark: Boolean, highContrast: Boolean, dynamic: ColorScheme?): ColorScheme {
    val amoled = t.base == ThemeBase.AMOLED
    val accent = hexColor(if (dark) t.accentDark else t.accentLight)
    val onAccent = if (accent.luminance() > 0.5f) Color.Black else Color.White
    var s = when {
        dynamic != null -> dynamic
        dark -> darkColorScheme(
            primary = accent, onPrimary = onAccent,
            secondary = accent, onSecondary = onAccent,
            background = BgDark, onBackground = Color(0xFFEDEDED),
            surface = BgDark, onSurface = Color(0xFFEDEDED),
            surfaceVariant = Color(0xFF2A2A2A), onSurfaceVariant = Color(0xFFB8B8B8),
            surfaceContainerLowest = Color(0xFF0E0E0E), surfaceContainerLow = Color(0xFF181818),
            surfaceContainer = Color(0xFF1C1C1C), surfaceContainerHigh = Color(0xFF242424), surfaceContainerHighest = Color(0xFF2E2E2E),
            surfaceBright = Color(0xFF383838), surfaceDim = BgDark,
            inverseSurface = Color(0xFFEDEDED), inverseOnSurface = Color(0xFF111111),
            outline = Color(0xFF5C5C5C), outlineVariant = Color(0xFF3A3A3A),
        )
        else -> lightColorScheme(
            primary = accent, onPrimary = onAccent,
            secondary = accent, onSecondary = onAccent,
            background = BgLight, onBackground = Color(0xFF111111),
            surface = BgLight, onSurface = Color(0xFF111111),
            surfaceVariant = Color(0xFFEDEDED), onSurfaceVariant = Color(0xFF4A4A4A),
            surfaceContainerLowest = BgLight, surfaceContainerLow = Color(0xFFF8F8F8),
            surfaceContainer = Color(0xFFF4F4F4), surfaceContainerHigh = Color(0xFFEDEDED), surfaceContainerHighest = Color(0xFFE6E6E6),
            surfaceBright = BgLight, surfaceDim = Color(0xFFDCDCDC),
            inverseSurface = Color(0xFF1E1E1E), inverseOnSurface = Color(0xFFF2F2F2),
            outline = Color(0xFF8A8A8A), outlineVariant = Color(0xFFD0D0D0),
        )
    }
    // Contêineres (chips selecionados, botões tonais) derivados do destaque, nunca do roxo padrão do Material.
    if (dynamic == null) {
        val container = blend(s.background, accent, if (dark) 0.28f else 0.14f)
        s = s.copy(
            primaryContainer = container, onPrimaryContainer = s.onSurface,
            secondaryContainer = container, onSecondaryContainer = s.onSurface,
            tertiary = accent, onTertiary = onAccent, tertiaryContainer = container, onTertiaryContainer = s.onSurface,
            surfaceTint = accent, inversePrimary = accent,
        )
    }
    if (amoled) {
        s = s.copy(
            background = BgAmoled, surface = BgAmoled,
            surfaceContainerLowest = BgAmoled, surfaceContainerLow = Color(0xFF080808),
            surfaceContainer = Color(0xFF0C0C0C), surfaceContainerHigh = Color(0xFF141414), surfaceContainerHighest = Color(0xFF1C1C1C),
            surfaceDim = BgAmoled,
        )
    }
    if (highContrast) {
        val text = if (dark) Color.White else Color.Black
        s = s.copy(onBackground = text, onSurface = text, onSurfaceVariant = text, outline = text)
    }
    return s
}

private fun blend(a: Color, b: Color, t: Float) =
    Color(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t)

private fun Color.luminance(): Float = 0.2126f * red + 0.7152f * green + 0.0722f * blue

fun shapes(cornerDp: Int) = Shapes(
    extraSmall = RoundedCornerShape((cornerDp / 3).dp),
    small = RoundedCornerShape((cornerDp / 2).dp),
    medium = RoundedCornerShape(cornerDp.dp),
    large = RoundedCornerShape((cornerDp * 4 / 3).dp),
    extraLarge = RoundedCornerShape((cornerDp * 2).dp),
)

/** Tamanho do texto do EMPETO × escala do Android (o `sp` já inclui a escala do sistema). */
fun typography(multiplier: Float): Typography {
    val base = Typography()
    fun TextStyle.scaled() = copy(fontSize = fontSize * multiplier, lineHeight = lineHeight * multiplier)
    return base.copy(
        displayLarge = base.displayLarge.scaled(), displayMedium = base.displayMedium.scaled(), displaySmall = base.displaySmall.scaled(),
        headlineLarge = base.headlineLarge.scaled(), headlineMedium = base.headlineMedium.scaled(), headlineSmall = base.headlineSmall.scaled(),
        titleLarge = base.titleLarge.scaled(), titleMedium = base.titleMedium.scaled(), titleSmall = base.titleSmall.scaled(),
        bodyLarge = base.bodyLarge.scaled(), bodyMedium = base.bodyMedium.scaled(), bodySmall = base.bodySmall.scaled(),
        labelLarge = base.labelLarge.scaled(), labelMedium = base.labelMedium.scaled(), labelSmall = base.labelSmall.scaled(),
    )
}

/** Mesmas regras da versão Slint: velocidade 0,5× / 1× / 1,6× e 60% no modo reduzido. */
fun motion(p: UiPrefs, systemAnimations: Boolean): MotionSpec {
    val enabled = when (p.motion) {
        Motion.OFF -> false
        Motion.SYSTEM -> systemAnimations
        else -> true
    }
    val speed = when (p.motionSpeed.toInt()) { 0 -> 0.5f; 2 -> 1.6f; else -> 1f }
    return MotionSpec(enabled, speed * if (p.motion == Motion.REDUCED) 0.6f else 1f)
}

fun systemAnimationsEnabled(context: Context): Boolean =
    Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) != 0f

fun systemHighContrast(context: Context): Boolean =
    Build.VERSION.SDK_INT >= 34 && (context.getSystemService(Context.UI_MODE_SERVICE) as UiModeManager).contrast > 0.5f

@Composable
fun EmpetoTheme(theme: ThemeView = DefaultTheme, prefs: UiPrefs = DefaultUiPrefs, content: @Composable () -> Unit) {
    val context = LocalContext.current
    val dark = isDark(theme.base, isSystemInDarkTheme())
    val highContrast = when (theme.contrast) {
        ContrastLevel.HIGH -> true
        ContrastLevel.SYSTEM -> systemHighContrast(context)
        ContrastLevel.NORMAL -> false
    }
    // Cores do papel de parede só existem no Android 12+; abaixo disso vale o destaque calculado pelo núcleo.
    val dynamic = if (theme.accentSource == AccentKind.WALLPAPER && Build.VERSION.SDK_INT >= 31) {
        if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    } else {
        null
    }
    CompositionLocalProvider(
        LocalCardStyle provides theme.card,
        LocalMotion provides motion(prefs, systemAnimationsEnabled(context)),
    ) {
        MaterialTheme(
            colorScheme = colorScheme(theme, dark, highContrast, dynamic),
            shapes = shapes(theme.cornerDp.toInt()),
            typography = typography(prefs.textMultiplier),
            content = content,
        )
    }
}

/** Cartão no estilo escolhido. "Vidro" usa um cartão translúcido até a M6 (desfoque real no Android 12+). */
@Composable
fun EmpetoCard(modifier: Modifier = Modifier, onClick: (() -> Unit)? = null, content: @Composable ColumnScope.() -> Unit) {
    val shape = MaterialTheme.shapes.medium
    when (LocalCardStyle.current) {
        CardStyle.OUTLINED -> if (onClick != null) OutlinedCard(onClick, modifier, shape = shape, content = content)
        else OutlinedCard(modifier, shape = shape, content = content)
        CardStyle.ELEVATED -> if (onClick != null) ElevatedCard(onClick, modifier, shape = shape, content = content)
        else ElevatedCard(modifier, shape = shape, content = content)
        CardStyle.GLASS -> {
            val colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh.copy(alpha = 0.72f))
            if (onClick != null) Card(onClick, modifier, shape = shape, colors = colors, content = content)
            else Card(modifier, shape = shape, colors = colors, content = content)
        }
        CardStyle.FILLED -> {
            val colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer)
            if (onClick != null) Card(onClick, modifier, shape = shape, colors = colors, content = content)
            else Card(modifier, shape = shape, colors = colors, content = content)
        }
    }
}
