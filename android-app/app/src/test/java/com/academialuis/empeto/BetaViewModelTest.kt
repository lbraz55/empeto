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
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.empeto_ffi.BackupInfo
import uniffi.empeto_ffi.CoreException
import uniffi.empeto_ffi.CoreInfo
import uniffi.empeto_ffi.Counts
import uniffi.empeto_ffi.EmpetoCoreInterface
import uniffi.empeto_ffi.Progress

@OptIn(ExperimentalCoroutinesApi::class)
class BetaViewModelTest {
    private val dispatcher = StandardTestDispatcher()

    @Before fun setUp() = Dispatchers.setMain(dispatcher)
    @After fun tearDown() = Dispatchers.resetMain()

    /** Núcleo falso: backup com senha "1234"; restaurar troca as contagens. */
    private class FakeCore : EmpetoCoreInterface {
        var counts = Counts(0, 56, 0, 0)
        override fun info() = CoreInfo("0.9.3", 8, "pt", true, counts)
        override fun restoreBackup(path: String, password: String?, progress: Progress): BackupInfo {
            if (password != "1234") throw CoreException.WrongPassword("Senha do backup incorreta.")
            counts = Counts(2, 60, 10, 120)
            return BackupInfo("0.9.2", 7, 0, true, counts)
        }
        override fun createBackup(destPath: String, password: String?, progress: Progress) = TODO()
        override fun currentThemeJson() = TODO()
        override fun importThemeJson(json: String) = TODO()
        override fun inspectBackup(path: String, password: String?) = TODO()
        override fun resetTheme() = TODO()
        override fun setLanguage(lang: String) = Unit
        override fun setThemeJson(json: String) = TODO()
    }

    @Test
    fun wrongPasswordAsksAgainThenRestoreRefreshesCounts() = runTest(dispatcher) {
        val vm = BetaViewModel({ FakeCore() }, dispatcher)
        advanceUntilIdle()
        assertEquals(56L, vm.state.value.info!!.counts.exercises)

        vm.restore("/cache/restore.zip")
        advanceUntilIdle()
        assertEquals("/cache/restore.zip", vm.state.value.passwordFor)
        assertEquals("Senha do backup incorreta.", vm.state.value.message)

        vm.restore("/cache/restore.zip", "1234")
        advanceUntilIdle()
        assertTrue(vm.state.value.restored)
        assertNull(vm.state.value.passwordFor)
        assertEquals(10L, vm.state.value.info!!.counts.sessions)
    }
}
