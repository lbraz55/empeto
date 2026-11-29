package com.academialuis.empeto

import android.net.Uri
import android.os.Bundle
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.core.app.LocaleManagerCompat
import androidx.core.os.LocaleListCompat
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import com.academialuis.empeto.ui.DefaultTheme
import com.academialuis.empeto.ui.DefaultUiPrefs
import com.academialuis.empeto.ui.EmpetoApp
import com.academialuis.empeto.ui.EmpetoTheme
import uniffi.empeto_ffi.EmpetoCore
import java.io.File

/** Beta da interface Kotlin (M2): tema personalizável, navegação, abertura e idiomas. */
class MainActivity : AppCompatActivity() {
    private val vm: BetaViewModel by viewModels {
        object : ViewModelProvider.Factory {
            @Suppress("UNCHECKED_CAST")
            override fun <T : ViewModel> create(modelClass: Class<T>): T = BetaViewModel({
                EmpetoCore.open(filesDir.absolutePath, cacheDir.absolutePath, systemLocaleTag())
            }) as T
        }
    }

    /** Idioma do aparelho (não o do app): é o que vale quando a preferência é "seguir o sistema". */
    private fun systemLocaleTag(): String = LocaleManagerCompat.getSystemLocales(this)[0]?.toLanguageTag() ?: "pt-BR"

    override fun onCreate(savedInstanceState: Bundle?) {
        // O logo fica só enquanto o núcleo abre o banco (sem espera fixa).
        installSplashScreen().setKeepOnScreenCondition { vm.state.value.info == null && vm.state.value.message == null }
        super.onCreate(savedInstanceState)
        vm.systemLocaleChanged(systemLocaleTag())
        setContent {
            val s by vm.state.collectAsState()
            // A preferência fica no banco (entra no backup e vale para a versão Slint); o AppCompat aplica.
            LaunchedEffect(s.ui?.language) { s.ui?.language?.let(::applyAppLanguage) }
            EmpetoTheme(s.theme ?: DefaultTheme, s.ui ?: DefaultUiPrefs) {
                EmpetoApp(vm, ::copyToCache)
            }
        }
    }

    private fun applyAppLanguage(code: String) {
        val wanted = if (code == "system") LocaleListCompat.getEmptyLocaleList() else LocaleListCompat.forLanguageTags(code)
        if (AppCompatDelegate.getApplicationLocales().toLanguageTags() != wanted.toLanguageTags()) {
            AppCompatDelegate.setApplicationLocales(wanted) // recria a Activity; o ViewModel continua.
        }
    }

    /** O SAF entrega um Uri; o núcleo lê um arquivo. Copia para o cache do app (apagado após restaurar). */
    private fun copyToCache(uri: Uri): String? = runCatching {
        val dest = File(cacheDir, "restore.zip")
        contentResolver.openInputStream(uri)!!.use { input -> dest.outputStream().use { input.copyTo(it) } }
        dest.absolutePath
    }.getOrNull()
}
