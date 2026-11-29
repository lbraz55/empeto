package com.academialuis.empeto.ui

import android.net.Uri
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.filled.DateRange
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.navigation.NavHostController
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import com.academialuis.empeto.BetaViewModel
import com.academialuis.empeto.R

/** Rotas. A barra inferior segue a ordem da 0.9.x (o Calendário entra na M4). */
object Routes {
    const val HOME = "home"
    const val PLANS = "plans"
    const val PLAN = "plan/{id}"
    const val HISTORY = "history"
    const val SESSION = "session/{id}"
    const val SETTINGS = "settings"
    fun plan(id: Long) = "plan/$id"
    fun session(id: Long) = "session/$id"
}

private val tabs = listOf(
    Triple(Routes.PLANS, R.string.tab_plans, Icons.AutoMirrored.Filled.List),
    Triple(Routes.HOME, R.string.tab_home, Icons.Filled.Home),
    Triple(Routes.HISTORY, R.string.tab_history, Icons.Filled.DateRange),
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EmpetoApp(vm: BetaViewModel, copy: (Uri) -> String?, nav: NavHostController = rememberNavController()) {
    val s by vm.state.collectAsState()
    val entry by nav.currentBackStackEntryAsState()
    val route = entry?.destination?.route ?: Routes.HOME
    val isTab = tabs.any { it.first == route }
    val motion = LocalMotion.current
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(titleOf(route))) },
                navigationIcon = {
                    if (!isTab) {
                        IconButton(onClick = { nav.popBackStack() }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back))
                        }
                    }
                },
                actions = {
                    if (route != Routes.SETTINGS) {
                        IconButton(onClick = { nav.navigate(Routes.SETTINGS) { launchSingleTop = true } }) {
                            Icon(Icons.Filled.Settings, stringResource(R.string.settings))
                        }
                    }
                },
            )
        },
        bottomBar = {
            if (isTab) {
                NavigationBar {
                    tabs.forEach { (r, label, icon) ->
                        NavigationBarItem(
                            selected = route == r,
                            onClick = {
                                nav.navigate(r) {
                                    popUpTo(Routes.HOME) { saveState = true }
                                    launchSingleTop = true
                                    restoreState = true
                                }
                            },
                            icon = { Icon(icon, null) },
                            label = { Text(stringResource(label)) },
                        )
                    }
                }
            }
        },
    ) { pad ->
        NavHost(
            nav,
            startDestination = Routes.HOME,
            modifier = Modifier.fillMaxSize().padding(pad),
            enterTransition = { fadeIn(motion.spec(220)) },
            exitTransition = { fadeOut(motion.spec(160)) },
        ) {
            composable(Routes.HOME) { HomeScreen(s, vm, copy) }
            composable(Routes.PLANS) { PlansScreen(s.plans) { nav.navigate(Routes.plan(it)) } }
            composable(Routes.PLAN, listOf(navArgument("id") { type = NavType.LongType })) { e ->
                val id = e.arguments!!.getLong("id")
                LaunchedEffect(id) { vm.openPlan(id) }
                s.plan?.takeIf { it.id == id }?.let { PlanScreen(it) }
            }
            composable(Routes.HISTORY) { HistoryScreen(s.history, vm::moreHistory) { nav.navigate(Routes.session(it)) } }
            composable(Routes.SESSION, listOf(navArgument("id") { type = NavType.LongType })) { e ->
                val id = e.arguments!!.getLong("id")
                LaunchedEffect(id) { vm.openSession(id) }
                s.session?.takeIf { it.id == id }?.let { SessionScreen(it) }
            }
            composable(Routes.SETTINGS) {
                SettingsScreen(
                    theme = s.theme ?: DefaultTheme,
                    ui = s.ui ?: DefaultUiPrefs,
                    palettes = s.palettes,
                    onTheme = vm::updateTheme,
                    onResetTheme = vm::resetTheme,
                    onUi = vm::updateUi,
                )
            }
        }
    }
    s.passwordFor?.let { path ->
        var pw by remember(path) { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = vm::dismissPassword,
            title = { Text(stringResource(R.string.backup_password)) },
            text = { OutlinedTextField(pw, { pw = it }, singleLine = true, visualTransformation = PasswordVisualTransformation()) },
            confirmButton = { TextButton(onClick = { vm.restore(path, pw) }) { Text(stringResource(R.string.restore)) } },
            dismissButton = { TextButton(onClick = vm::dismissPassword) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

private fun titleOf(route: String) = when (route) {
    Routes.PLANS, Routes.PLAN -> R.string.tab_plans
    Routes.HISTORY, Routes.SESSION -> R.string.tab_history
    Routes.SETTINGS -> R.string.settings
    else -> R.string.app_name
}
