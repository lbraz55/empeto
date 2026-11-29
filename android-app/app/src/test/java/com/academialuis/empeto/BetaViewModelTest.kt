package com.academialuis.empeto

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.empeto_ffi.BackupInfo
import uniffi.empeto_ffi.CoreException
import uniffi.empeto_ffi.CoreInfo
import uniffi.empeto_ffi.Counts
import uniffi.empeto_ffi.EmpetoCoreInterface
import uniffi.empeto_ffi.ExerciseQuery
import uniffi.empeto_ffi.HistoryPage
import uniffi.empeto_ffi.Period
import uniffi.empeto_ffi.PlanDetail
import uniffi.empeto_ffi.PlanRow
import uniffi.empeto_ffi.Progress
import uniffi.empeto_ffi.Schedule
import uniffi.empeto_ffi.SessionDetail
import uniffi.empeto_ffi.SessionRow
import uniffi.empeto_ffi.ThemeBase
import uniffi.empeto_ffi.ThemeView
import uniffi.empeto_ffi.UiPrefs
import com.academialuis.empeto.ui.DefaultTheme
import com.academialuis.empeto.ui.DefaultUiPrefs

/** Núcleo falso: backup com senha "1234"; restaurar troca as contagens e o histórico. */
class FakeCore : EmpetoCoreInterface {
    var counts = Counts(0, 56, 0, 0)
    var sessions = 0
    override fun info() = CoreInfo("0.9.3", 8, "pt", true, counts)
    override fun restoreBackup(path: String, password: String?, progress: Progress): BackupInfo {
        if (password != "1234") throw CoreException.WrongPassword("Senha do backup incorreta.")
        counts = Counts(1, 60, 150, 1200)
        sessions = 150
        return BackupInfo("0.9.2", 7, 0, true, counts)
    }
    override fun plans(): List<PlanRow> {
        plansCalls++
        return if (sessions == 0) emptyList() else listOf(PlanRow(1, "ABC", "3 dia(s)", true, false))
    }
    override fun plan(id: Long) = PlanDetail(id, "ABC", "", Schedule.WEEKDAY, "3 dia(s)", true, false, emptyList())
    override fun history(limit: UInt): HistoryPage {
        val n = minOf(limit.toInt(), sessions)
        return HistoryPage(sessions.toLong(), (1..n).map { SessionRow(it.toLong(), 0, null, 1, 1, 1, "d", "t", "s") })
    }
    override fun sessionDetail(id: Long) = SessionDetail(id, "t", "w", "s", "", emptyList())
    var theme = DefaultTheme
    var ui = DefaultUiPrefs
    var plansCalls = 0
    override fun theme() = theme
    // O núcleo limita os cantos a 28 e calcula a cor exibida.
    override fun setTheme(v: ThemeView) = v.copy(cornerDp = minOf(v.cornerDp, 28u), accentLight = "#123456").also { theme = it }
    override fun resetTheme() = DefaultTheme.also { theme = it }
    override fun uiPrefs() = ui
    override fun setUiPrefs(v: UiPrefs) = v.copy(textMultiplier = if (v.textSize.toInt() == 3) 1.4f else 1f).also { ui = it }
    override fun palettes() = emptyList<uniffi.empeto_ffi.PaletteColor>()
    override fun createBackup(destPath: String, password: String?, progress: Progress) = TODO()
    override fun diary(limit: UInt) = TODO()
    override fun evolution(key: String, period: Period) = TODO()
    override fun exercises(query: ExerciseQuery, limit: UInt) = TODO()
    override fun exportThemeFile() = TODO()
    override fun historyExercises() = TODO()
    override fun importThemeFile(json: String) = TODO()
    override fun inspectBackup(path: String, password: String?) = TODO()
    override fun monthReport(year: Int, month: UInt) = TODO()
    override fun search(query: String) = TODO()
    override fun setLanguage(lang: String) = Unit
}

@OptIn(ExperimentalCoroutinesApi::class)
class BetaViewModelTest {
    private val dispatcher = StandardTestDispatcher()

    @Before fun setUp() = Dispatchers.setMain(dispatcher)
    @After fun tearDown() = Dispatchers.resetMain()

    @Test
    fun wrongPasswordAsksAgainThenRestoreRefreshesEverything() = runTest(dispatcher) {
        val vm = BetaViewModel({ FakeCore() }, dispatcher)
        advanceUntilIdle()
        assertEquals(56L, vm.state.value.info!!.counts.exercises)
        assertTrue(vm.state.value.plans.isEmpty())

        vm.restore("/cache/restore.zip")
        advanceUntilIdle()
        assertEquals("/cache/restore.zip", vm.state.value.passwordFor)
        assertEquals("Senha do backup incorreta.", vm.state.value.message)

        vm.restore("/cache/restore.zip", "1234")
        advanceUntilIdle()
        assertTrue(vm.state.value.restored)
        assertNull(vm.state.value.passwordFor)
        assertEquals(150L, vm.state.value.info!!.counts.sessions)
        assertEquals(1, vm.state.value.plans.size)
        // Histórico paginado de 100 em 100, como na 0.9.x.
        assertEquals(100, vm.state.value.history!!.items.size)
        vm.moreHistory()
        advanceUntilIdle()
        assertEquals(150, vm.state.value.history!!.items.size)
    }

    @Test
    fun openAndBackFromPlanAndSession() = runTest(dispatcher) {
        val vm = BetaViewModel({ FakeCore() }, dispatcher)
        advanceUntilIdle()
        vm.openPlan(1)
        advanceUntilIdle()
        assertEquals("ABC", vm.state.value.plan!!.name)
        vm.openSession(7)
        advanceUntilIdle()
        assertNull("abrir uma sessão fecha a ficha", vm.state.value.plan)
        assertEquals(7L, vm.state.value.session!!.id)
        assertTrue(vm.back())
        assertFalse(vm.back())
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class AppearanceViewModelTest {
    private val dispatcher = StandardTestDispatcher()

    @Before fun setUp() = Dispatchers.setMain(dispatcher)
    @After fun tearDown() = Dispatchers.resetMain()

    @Test
    fun themeAndUiChangesUseWhatTheCoreReturns() = runTest(dispatcher) {
        val core = FakeCore()
        val vm = BetaViewModel({ core }, dispatcher)
        advanceUntilIdle()
        assertEquals(ThemeBase.SYSTEM, vm.state.value.theme!!.base)

        vm.updateTheme { it.copy(base = ThemeBase.AMOLED, cornerDp = 99u) }
        advanceUntilIdle()
        assertEquals(ThemeBase.AMOLED, vm.state.value.theme!!.base)
        assertEquals(28u, vm.state.value.theme!!.cornerDp)
        assertEquals("#123456", vm.state.value.theme!!.accentLight)
        vm.resetTheme()
        advanceUntilIdle()
        assertEquals(DefaultTheme, vm.state.value.theme)

        val before = core.plansCalls
        vm.updateUi { it.copy(textSize = 3.toUByte()) }
        advanceUntilIdle()
        assertEquals(1.4f, vm.state.value.ui!!.textMultiplier)
        assertEquals("só o tamanho do texto não recarrega as listas", before, core.plansCalls)
        vm.updateUi { it.copy(language = "en") }
        advanceUntilIdle()
        assertEquals("en", vm.state.value.ui!!.language)
        assertTrue("trocar o idioma recarrega os textos montados pelo núcleo", core.plansCalls > before)
    }
}
