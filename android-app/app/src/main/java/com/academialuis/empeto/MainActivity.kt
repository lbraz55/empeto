package com.academialuis.empeto

import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import uniffi.empeto_ffi.EmpetoCore
import java.io.File
import java.util.Locale

/** Beta da interface Kotlin (M0): abre o núcleo Rust, mostra o banco e restaura um backup da versão Slint. */
class MainActivity : ComponentActivity() {
    private val vm: BetaViewModel by viewModels {
        object : ViewModelProvider.Factory {
            @Suppress("UNCHECKED_CAST")
            override fun <T : ViewModel> create(modelClass: Class<T>): T = BetaViewModel({
                EmpetoCore.open(filesDir.absolutePath, cacheDir.absolutePath, Locale.getDefault().toLanguageTag())
            }) as T
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            // Monocromático, como a identidade EMPETO; o tema personalizável chega na M2.
            MaterialTheme(colorScheme = if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme()) {
                BetaScreen(vm, ::copyToCache)
            }
        }
    }

    /** O SAF entrega um Uri; o núcleo lê um arquivo. Copia para o cache do app (apagado após restaurar). */
    private fun copyToCache(uri: Uri): String? = runCatching {
        val dest = File(cacheDir, "restore.zip")
        contentResolver.openInputStream(uri)!!.use { input -> dest.outputStream().use { input.copyTo(it) } }
        dest.absolutePath
    }.getOrNull()
}

@Composable
private fun BetaScreen(vm: BetaViewModel, copy: (Uri) -> String?) {
    val s by vm.state.collectAsState()
    val unreadable = stringResource(R.string.file_unreadable)
    var error by remember { mutableStateOf<String?>(null) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let { copy(it)?.let(vm::restore) ?: run { error = unreadable } }
    }
    Scaffold { pad ->
        Column(
            Modifier.fillMaxSize().padding(pad).padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(stringResource(R.string.app_name), style = MaterialTheme.typography.headlineMedium)
            Text(stringResource(R.string.beta_intro), style = MaterialTheme.typography.bodyMedium)
            s.info?.let { i ->
                Text(stringResource(R.string.core_version, i.coreVersion, i.schemaVersion))
                Text(stringResource(R.string.counts, i.counts.plans, i.counts.exercises, i.counts.sessions, i.counts.sets))
                if (!i.integrityOk) Text(stringResource(R.string.integrity_failed), color = MaterialTheme.colorScheme.error)
            }
            if (s.restored) Text(stringResource(R.string.restored))
            (s.message ?: error)?.let { Text(it, color = MaterialTheme.colorScheme.error) }
            if (s.busy) CircularProgressIndicator()
            Button(onClick = { error = null; pick.launch(arrayOf("application/zip", "application/octet-stream")) }, enabled = !s.busy) {
                Text(stringResource(R.string.restore_backup))
            }
        }
    }
    s.passwordFor?.let { path ->
        var pw by remember(path) { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = vm::dismissPassword,
            title = { Text(stringResource(R.string.backup_password)) },
            text = {
                OutlinedTextField(pw, { pw = it }, singleLine = true, visualTransformation = PasswordVisualTransformation())
            },
            confirmButton = { TextButton(onClick = { vm.restore(path, pw) }) { Text(stringResource(R.string.restore)) } },
            dismissButton = { TextButton(onClick = vm::dismissPassword) { Text(stringResource(R.string.cancel)) } },
        )
    }
}
