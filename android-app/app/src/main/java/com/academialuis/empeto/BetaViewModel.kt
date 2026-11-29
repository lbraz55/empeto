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
import uniffi.empeto_ffi.Progress

/** Estado da tela do beta (M0/M1): informações do banco e restauração de backup. */
data class BetaState(
    val info: CoreInfo? = null,
    val busy: Boolean = false,
    /** Mensagem já traduzida (do núcleo ou de strings.xml). */
    val message: String? = null,
    /** Backup pedindo senha: guarda o arquivo para tentar de novo. */
    val passwordFor: String? = null,
    val restored: Boolean = false,
)

/**
 * Toda chamada ao núcleo roda em [io] (o núcleo serializa o acesso ao banco com um Mutex).
 * Regras ficam no Rust: aqui só há estado de tela.
 */
class BetaViewModel(
    private val openCore: () -> EmpetoCoreInterface,
    private val io: CoroutineDispatcher = Dispatchers.IO,
) : ViewModel() {
    private val _state = MutableStateFlow(BetaState(busy = true))
    val state: StateFlow<BetaState> = _state
    private var core: EmpetoCoreInterface? = null

    init {
        viewModelScope.launch { refresh() }
    }

    private suspend fun core(): EmpetoCoreInterface = core ?: withContext(io) { openCore() }.also { core = it }

    private suspend fun refresh() {
        try {
            val info = withContext(io) { core().info() }
            _state.update { it.copy(info = info, busy = false) }
        } catch (e: CoreException) {
            _state.update { it.copy(busy = false, message = e.userMessage()) }
        }
    }

    /** Restaura o backup copiado para [path]. Senha errada ou ausente volta como pedido de senha. */
    fun restore(path: String, password: String? = null) {
        _state.update { it.copy(busy = true, message = null, passwordFor = null, restored = false) }
        viewModelScope.launch {
            try {
                withContext(io) { core().restoreBackup(path, password?.ifBlank { null }, NoCancel) }
                _state.update { it.copy(restored = true) }
                refresh()
            } catch (e: CoreException.WrongPassword) {
                _state.update { it.copy(busy = false, passwordFor = path, message = e.userMessage()) }
            } catch (e: CoreException) {
                _state.update { it.copy(busy = false, message = e.userMessage()) }
            }
        }
    }

    fun dismissPassword() = _state.update { it.copy(passwordFor = null) }

    private object NoCancel : Progress {
        override fun onProgress(done: UInt, total: UInt) = Unit
        override fun cancelled() = false
    }
}

/** Mensagem já traduzida pelo núcleo (`CoreError` é exportado como `flat_error`). */
fun CoreException.userMessage(): String = message.orEmpty()
