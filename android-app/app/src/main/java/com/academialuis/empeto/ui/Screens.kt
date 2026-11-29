package com.academialuis.empeto.ui

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.academialuis.empeto.BetaState
import com.academialuis.empeto.BetaViewModel
import com.academialuis.empeto.R
import uniffi.empeto_ffi.HistoryPage
import uniffi.empeto_ffi.PlanDetail
import uniffi.empeto_ffi.PlanRow
import uniffi.empeto_ffi.SessionDetail

@Composable
fun HomeScreen(s: BetaState, vm: BetaViewModel, copy: (Uri) -> String?) {
    val unreadable = stringResource(R.string.file_unreadable)
    var error by remember { mutableStateOf<String?>(null) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let { copy(it)?.let(vm::restore) ?: run { error = unreadable } }
    }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        EmpetoCard(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(stringResource(R.string.beta_intro), style = MaterialTheme.typography.bodyMedium)
                s.info?.let { i ->
                    Text(stringResource(R.string.core_version, i.coreVersion, i.schemaVersion), style = MaterialTheme.typography.bodySmall)
                    Text(stringResource(R.string.counts, i.counts.plans, i.counts.exercises, i.counts.sessions, i.counts.sets))
                    if (!i.integrityOk) Text(stringResource(R.string.integrity_failed), color = MaterialTheme.colorScheme.error)
                }
            }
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
private fun ListScreen(content: LazyListScope.() -> Unit) {
    LazyColumn(
        Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        content = content,
    )
}

@Composable
fun RowCard(title: String, subtitle: String, onClick: (() -> Unit)? = null) {
    EmpetoCard(Modifier.fillMaxWidth(), onClick = onClick) {
        Column(Modifier.padding(16.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium)
            if (subtitle.isNotEmpty()) {
                Text(subtitle, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

@Composable
fun PlansScreen(plans: List<PlanRow>, open: (Long) -> Unit) = ListScreen {
    if (plans.isEmpty()) item { Text(stringResource(R.string.no_plans)) }
    items(plans, key = { it.id }) { p -> RowCard(p.name, p.subtitle) { open(p.id) } }
}

@Composable
fun HistoryScreen(h: HistoryPage?, more: () -> Unit, open: (Long) -> Unit) = ListScreen {
    if (h == null || h.items.isEmpty()) item { Text(stringResource(R.string.no_sessions)) }
    items(h?.items.orEmpty(), key = { it.id }) { r -> RowCard(r.title, "${r.date}\n${r.subtitle}") { open(r.id) } }
    if (h != null && h.total > h.items.size) item { TextButton(onClick = more) { Text(stringResource(R.string.show_more)) } }
}

@Composable
fun PlanScreen(p: PlanDetail) = ListScreen {
    item {
        Column {
            Text(p.name, style = MaterialTheme.typography.headlineSmall)
            if (p.description.isNotEmpty()) Text(p.description)
            Text(p.subtitle, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
    p.days.forEach { d ->
        item(key = "d${d.id}") {
            Text(
                if (d.weekdaysText.isEmpty()) d.name else "${d.name} · ${d.weekdaysText}",
                style = MaterialTheme.typography.titleSmall,
                color = MaterialTheme.colorScheme.primary,
                modifier = Modifier.padding(top = 8.dp),
            )
        }
        items(d.exercises, key = { "e${it.id}" }) { e -> RowCard(e.name, e.target) }
    }
}

@Composable
fun SessionScreen(d: SessionDetail) = ListScreen {
    item {
        Column {
            Text(d.title, style = MaterialTheme.typography.headlineSmall)
            Text(d.`when`)
            Text(d.summary, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            if (d.notes.isNotEmpty()) Text(d.notes)
        }
    }
    items(d.exercises) { e ->
        RowCard(e.title, listOf(e.subtitle, e.badge, e.lines.joinToString("\n"), e.notes).filter { it.isNotEmpty() }.joinToString("\n"))
    }
}
