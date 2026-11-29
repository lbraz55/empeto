package com.academialuis.empeto

import org.junit.Assert.assertEquals
import org.junit.Test
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

/** Toda frase da interface Kotlin existe em pt-BR, en e es, com os mesmos marcadores (%1$d…). */
class StringsParityTest {
    private fun read(dir: String): Map<String, String> {
        val doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(File("src/main/res/$dir/strings.xml"))
        val nodes = doc.getElementsByTagName("string")
        return (0 until nodes.length).associate { i ->
            val e = nodes.item(i)
            e.attributes.getNamedItem("name").nodeValue to e.textContent
        }
    }

    private fun markers(s: String) = Regex("%\\d+\\$[sd]").findAll(s).map { it.value }.sorted().toList()

    @Test
    fun everyLanguageHasEveryString() {
        val pt = read("values") - "app_name" // o nome do app não se traduz
        for (dir in listOf("values-en", "values-es")) {
            val other = read(dir)
            assertEquals("chaves de $dir", pt.keys.sorted(), other.keys.sorted())
            pt.forEach { (k, v) -> assertEquals("marcadores de $k em $dir", markers(v), markers(other.getValue(k))) }
        }
    }
}
