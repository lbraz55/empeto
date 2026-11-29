package com.academialuis.empeto

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.empeto_ffi.EmpetoCore
import uniffi.empeto_ffi.Period
import java.io.File
import java.nio.file.Files

/** Kotlin → UniFFI → núcleo Rust sobre o banco real da 0.9.1 (tests/fixtures/0.9.1). */
class Fixture091Test {
    private fun openFixture(): EmpetoCore {
        val fixtures = File(System.getProperty("empeto.fixtures")!!, "0.9.1")
        val dir = Files.createTempDirectory("empeto").toFile()
        val files = File(dir, "files").apply { mkdirs() }
        val cache = File(dir, "cache").apply { mkdirs() }
        File(fixtures, "workout.db").copyTo(File(files, "workout.db"))
        return EmpetoCore.open(files.absolutePath, cache.absolutePath, "pt-BR")
    }

    @Test
    fun readsTheSameNumbersAsVersion091() {
        val core = openFixture()
        val info = core.info()
        assertEquals(8L, info.schemaVersion)
        assertEquals(3L, info.counts.sessions)
        assertEquals(39L, info.counts.sets)

        assertEquals(
            listOf("2 dia(s) · 2 exercício(s) · Sequência A → B", "3 dia(s) · 10 exercício(s) · Seg, Ter, Qua, Qui, Sex"),
            core.plans().map { it.subtitle },
        )
        val history = core.history(100u)
        assertEquals(3L, history.total)
        assertEquals("4 exercício(s) · 13 série(s) · volume 5.796 kg · 0 min", history.items[0].subtitle)
        val detail = core.sessionDetail(history.items[0].id)
        assertEquals("Série 1: 45 kg × 12  (plan. 40 kg × 8–12)", detail.exercises[0].lines[0])
        assertTrue(core.evolution(core.historyExercises()[0].key, Period.ALL).size == 3)
        core.close()
    }
}
