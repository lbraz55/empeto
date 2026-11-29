package com.academialuis.empeto

import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import uniffi.empeto_ffi.EmpetoCore
import uniffi.empeto_ffi.PlanDetail
import uniffi.empeto_ffi.SessionDetail
import java.io.File
import java.util.Locale

/** Beta da interface Kotlin (M1): lê o mesmo núcleo Rust e mostra fichas e histórico, só leitura. */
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
                BetaApp(vm, ::copyToCache)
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

private enum class Tab { HOME, PLANS, HISTORY }

@Composable
private fun BetaApp(vm: BetaViewModel, copy: (Uri) -> String?) {
    val s by vm.state.collectAsState()
    var tab by rememberSaveable { mutableIntStateOf(Tab.HOME.ordinal) }
    BackHandler(enabled = s.plan != null || s.session != null) { vm.back() }
    Scaffold(
        bottomBar = {
            NavigationBar {
                listOf(Tab.HOME to R.string.tab_home, Tab.PLANS to R.string.tab_plans, Tab.HISTORY to R.string.tab_history)
                    .forEach { (t, label) ->
                        NavigationBarItem(
                            selected = tab == t.ordinal,
                            onClick = { vm.back(); tab = t.ordinal },
                            icon = {},
                            label = { Text(stringResource(label)) },
                        )
                    }
            }
        },
    ) { pad ->
        val content = Modifier.fillMaxSize().padding(pad)
        when {
            s.plan != null -> PlanScreen(s.plan!!, content)
            s.session != null -> SessionScreen(s.session!!, content)
            tab == Tab.PLANS.ordinal -> ListScreen(content) {
                if (s.plans.isEmpty()) item { Text(stringResource(R.string.no_plans)) }
                items(s.plans, key = { it.id }) { p -> Row(p.name, p.subtitle) { vm.openPlan(p.id) } }
            }
            tab == Tab.HISTORY.ordinal -> ListScreen(content) {
                val h = s.history
                if (h == null || h.items.isEmpty()) item { Text(stringResource(R.string.no_sessions)) }
                items(h?.items.orEmpty(), key = { it.id }) { r -> Row(r.title, "${r.date}\n${r.subtitle}") { vm.openSession(r.id) } }
                if (h != null && h.total > h.items.size) {
                    item { TextButton(onClick = vm::moreHistory) { Text(stringResource(R.string.show_more)) } }
                }
            }
            else -> HomeScreen(vm, copy, content)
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

@Composable
private fun HomeScreen(vm: BetaViewModel, copy: (Uri) -> String?, modifier: Modifier) {
    val s by vm.state.collectAsState()
    val unreadable = stringResource(R.string.file_unreadable)
    var error by remember { mutableStateOf<String?>(null) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let { copy(it)?.let(vm::restore) ?: run { error = unreadable } }
    }
    Column(modifier.padding(24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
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

@Composable
private fun ListScreen(modifier: Modifier, content: LazyListScope.() -> Unit) {
    LazyColumn(modifier, contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp), content = content)
}

@Composable
private fun Row(title: String, subtitle: String, onClick: (() -> Unit)? = null) {
    Column(
        Modifier.fillMaxWidth().let { if (onClick != null) it.clickable(onClick = onClick) else it }.padding(vertical = 10.dp),
    ) {
        Text(title, style = MaterialTheme.typography.titleMedium)
        if (subtitle.isNotEmpty()) Text(subtitle, style = MaterialTheme.typography.bodyMedium)
    }
    HorizontalDivider()
}

@Composable
private fun PlanScreen(p: PlanDetail, modifier: Modifier) = ListScreen(modifier) {
    item {
        Text(p.name, style = MaterialTheme.typography.headlineSmall)
        if (p.description.isNotEmpty()) Text(p.description)
        Text(p.subtitle, style = MaterialTheme.typography.bodyMedium)
    }
    p.days.forEach { d ->
        item(key = "d${d.id}") {
            Text(
                if (d.weekdaysText.isEmpty()) d.name else "${d.name} · ${d.weekdaysText}",
                style = MaterialTheme.typography.titleSmall,
                modifier = Modifier.padding(top = 16.dp),
            )
        }
        items(d.exercises, key = { "e${it.id}" }) { e -> Row(e.name, e.target) }
    }
}

@Composable
private fun SessionScreen(d: SessionDetail, modifier: Modifier) = ListScreen(modifier) {
    item {
        Text(d.title, style = MaterialTheme.typography.headlineSmall)
        Text(d.`when`)
        Text(d.summary, style = MaterialTheme.typography.bodyMedium)
        if (d.notes.isNotEmpty()) Text(d.notes)
    }
    items(d.exercises) { e ->
        Row(e.title, listOf(e.subtitle, e.badge, e.lines.joinToString("\n"), e.notes).filter { it.isNotEmpty() }.joinToString("\n"))
    }
}
