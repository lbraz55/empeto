package com.academialuis.empeto

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.empeto_ffi.CoreException
import uniffi.empeto_ffi.CoreInfo
import uniffi.empeto_ffi.EmpetoCoreInterface
import uniffi.empeto_ffi.HistoryPage
import uniffi.empeto_ffi.PaletteColor
import uniffi.empeto_ffi.PlanDetail
import uniffi.empeto_ffi.PlanRow
import uniffi.empeto_ffi.Progress
import uniffi.empeto_ffi.SessionDetail
import uniffi.empeto_ffi.ThemeView
import uniffi.empeto_ffi.UiPrefs

/** Estado do beta: banco, aparência, fichas, histórico, detalhes e restauração de backup. */
data class BetaState(
    val info: CoreInfo? = null,
    /** Tema e preferências de interface vindos do núcleo (null até abrir o banco: usa o padrão). */
    val theme: ThemeView? = null,
    val ui: UiPrefs? = null,
    val palettes: List<PaletteColor> = emptyList(),
    val plans: List<PlanRow> = emptyList(),
    val history: HistoryPage? = null,
    /** Ficha ou sessão aberta (no máximo uma; o botão Voltar fecha). */
    val plan: PlanDetail? = null,
    val session: SessionDetail? = null,
    val busy: Boolean = false,
    /** Mensagem já traduzida (do núcleo ou de strings.xml). */
    val message: String? = null,
    /** Backup pedindo senha: guarda o arquivo para tentar de novo. */
    val passwordFor: String? = null,
    val restored: Boolean = false,
)

/**
 * Toda chamada ao núcleo roda em [io] (o núcleo serializa o acesso ao banco com um Mutex).
 * Regras e textos vêm do Rust: aqui só há estado de tela.
 */
class BetaViewModel(
    private val openCore: () -> EmpetoCoreInterface,
    private val io: CoroutineDispatcher = Dispatchers.IO,
) : ViewModel() {
    private val _state = MutableStateFlow(BetaState(busy = true))
    val state: StateFlow<BetaState> = _state
    private var core: EmpetoCoreInterface? = null
    private var historyLimit = PAGE

    init {
        viewModelScope.launch { refresh() }
    }

    private suspend fun core(): EmpetoCoreInterface = core ?: withContext(io) { openCore() }.also { core = it }

    /** Executa [block] no núcleo; erros viram mensagem na tela. */
    private fun run(block: suspend () -> Unit) {
        viewModelScope.launch {
            try {
                block()
            } catch (e: CoreException) {
                _state.update { it.copy(busy = false, message = e.userMessage()) }
            }
        }
    }

    private suspend fun refresh() {
        try {
            val c = core()
            val loaded = withContext(io) {
                Loaded(c.info(), c.theme(), c.uiPrefs(), c.palettes(), c.plans(), c.history(historyLimit.toUInt()))
            }
            _state.update {
                it.copy(
                    info = loaded.info, theme = loaded.theme, ui = loaded.ui, palettes = loaded.palettes,
                    plans = loaded.plans, history = loaded.history, busy = false,
                )
            }
        } catch (e: CoreException) {
            _state.update { it.copy(busy = false, message = e.userMessage()) }
        }
    }

    fun openPlan(id: Long) = run {
        val p = withContext(io) { core().plan(id) }
        _state.update { it.copy(plan = p, session = null) }
    }

    fun openSession(id: Long) = run {
        val s = withContext(io) { core().sessionDetail(id) }
        _state.update { it.copy(session = s, plan = null) }
    }

    /** Volta da ficha/sessão aberta. Devolve false se não havia nada aberto. */
    fun back(): Boolean {
        val open = _state.value.plan != null || _state.value.session != null
        _state.update { it.copy(plan = null, session = null) }
        return open
    }

    fun moreHistory() = run {
        historyLimit += PAGE
        val h = withContext(io) { core().history(historyLimit.toUInt()) }
        _state.update { it.copy(history = h) }
    }

    /** Restaura o backup copiado para [path]. Senha errada ou ausente volta como pedido de senha. */
    fun restore(path: String, password: String? = null) {
        _state.update { it.copy(busy = true, message = null, passwordFor = null, restored = false) }
        viewModelScope.launch {
            try {
                withContext(io) { core().restoreBackup(path, password?.ifBlank { null }, NoCancel) }
                _state.update { it.copy(restored = true, plan = null, session = null) }
                historyLimit = PAGE
                refresh()
            } catch (e: CoreException.WrongPassword) {
                _state.update { it.copy(busy = false, passwordFor = path, message = e.userMessage()) }
            } catch (e: CoreException) {
                _state.update { it.copy(busy = false, message = e.userMessage()) }
            }
        }
    }

    fun dismissPassword() = _state.update { it.copy(passwordFor = null) }

    /** Ajusta o tema em tempo real; o núcleo valida e devolve o que deve ser aplicado. */
    fun updateTheme(change: (ThemeView) -> ThemeView) = run {
        val current = _state.value.theme ?: return@run
        val applied = withContext(io) { core().setTheme(change(current)) }
        _state.update { it.copy(theme = applied) }
    }

    fun resetTheme() = run {
        val applied = withContext(io) { core().resetTheme() }
        _state.update { it.copy(theme = applied) }
    }

    /** Idioma, texto e animações. Textos montados pelo núcleo (listas) são recarregados no novo idioma. */
    fun updateUi(change: (UiPrefs) -> UiPrefs) = run {
        val current = _state.value.ui ?: return@run
        val c = core()
        val applied = withContext(io) { c.setUiPrefs(change(current)) }
        _state.update { it.copy(ui = applied) }
        if (applied.language != current.language) refresh()
    }

    private var systemTag: String? = null

    /** Idioma do aparelho (vale para "seguir o sistema"). Chamado a cada criação da Activity; só age se mudou. */
    fun systemLocaleChanged(tag: String) {
        if (systemTag == null) { systemTag = tag; return } // o núcleo já abriu com ele
        if (tag == systemTag) return
        systemTag = tag
        run {
            withContext(io) { core().setLanguage(tag) }
            refresh()
        }
    }

    private data class Loaded(
        val info: CoreInfo,
        val theme: ThemeView,
        val ui: UiPrefs,
        val palettes: List<PaletteColor>,
        val plans: List<PlanRow>,
        val history: HistoryPage,
    )

    private object NoCancel : Progress {
        override fun onProgress(done: UInt, total: UInt) = Unit
        override fun cancelled() = false
    }

    private companion object {
        /** Mesma paginação do histórico da 0.9.x. */
        const val PAGE = 100
    }
}

/** Mensagem já traduzida pelo núcleo (`CoreError` é exportado como `flat_error`). */
fun CoreException.userMessage(): String = message.orEmpty()
