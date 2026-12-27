package app.aerocode.companion.ui

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.aerocode.companion.model.ByokProvider
import app.aerocode.companion.model.ChatMessage
import app.aerocode.companion.model.ChatMode
import app.aerocode.companion.model.FileResponse
import app.aerocode.companion.model.PairingParser
import app.aerocode.companion.model.PingResponse
import app.aerocode.companion.model.RelayChatRequest
import app.aerocode.companion.model.RuntimeStatsDto
import app.aerocode.companion.model.TerminalInputRequest
import app.aerocode.companion.model.TerminalTabDto
import app.aerocode.companion.model.WorkspaceEntryDto
import app.aerocode.companion.network.CompanionApiClient
import app.aerocode.companion.network.DirectByokClient
import app.aerocode.companion.security.CredentialStore
import app.aerocode.companion.security.EncryptedCredentialStore
import app.aerocode.companion.security.StoredByokConfig
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.UUID

enum class CompanionTab(val label: String) {
    CONNECT("Connect"),
    CONTROL("Control"),
    CHAT("BYOK Chat"),
}

data class CompanionUiState(
    val activeTab: CompanionTab = CompanionTab.CONNECT,

    // Connect / Pair tab
    val pairingUriInput: String = "",
    val hostUrlInput: String = "",
    val tokenInput: String = "",
    val hasSavedToken: Boolean = false,
    val isPinging: Boolean = false,
    val connectedPing: PingResponse? = null,
    val connectMessage: String? = null,
    val connectError: String? = null,

    // Remote Desktop Control tab
    val isLoadingControl: Boolean = false,
    val controlError: String? = null,
    val controlNotice: String? = null,
    val stats: RuntimeStatsDto? = null,
    val workspaceRoot: String = "",
    val workspaceEntries: List<WorkspaceEntryDto> = emptyList(),
    val pathHistory: List<String> = emptyList(),
    val openFile: FileResponse? = null,
    val terminals: List<TerminalTabDto> = emptyList(),
    val selectedTerminalId: Long? = null,
    val terminalOutput: String = "",
    val terminalCommandInput: String = "",

    // BYOK Chat tab
    val chatMode: ChatMode = ChatMode.DESKTOP_RELAY,
    val byokProvider: ByokProvider = ByokProvider.ANTHROPIC,
    val byokEndpoint: String = ByokProvider.ANTHROPIC.defaultEndpoint,
    val byokModel: String = ByokProvider.ANTHROPIC.defaultModel,
    val byokApiKeyInput: String = "",
    val desktopProfileIdInput: String = "",
    val systemPromptInput: String = "",
    val chatPromptInput: String = "",
    val isSendingChat: Boolean = false,
    val byokNotice: String? = null,
    val messages: List<ChatMessage> = emptyList(),
)

class CompanionViewModel(application: Application) : AndroidViewModel(application) {
    private val store: CredentialStore = EncryptedCredentialStore(application)
    private val apiClient = CompanionApiClient()
    private val directByokClient = DirectByokClient()

    private val _uiState = MutableStateFlow(CompanionUiState())
    val uiState: StateFlow<CompanionUiState> = _uiState.asStateFlow()

    init {
        val companion = store.loadCompanionConfig()
        val byok = store.loadByokConfig()
        _uiState.update {
            it.copy(
                hostUrlInput = companion.baseUrl,
                tokenInput = companion.token,
                hasSavedToken = companion.token.isNotBlank(),
                byokProvider = byok.provider,
                byokEndpoint = byok.endpoint,
                byokModel = byok.model,
                byokApiKeyInput = byok.apiKey,
                desktopProfileIdInput = byok.desktopProfileId,
            )
        }
        if (companion.baseUrl.isNotBlank() && companion.token.isNotBlank()) {
            testAndSaveConnection(persist = false)
        }
    }

    fun selectTab(tab: CompanionTab) {
        _uiState.update { it.copy(activeTab = tab) }
        if (tab == CompanionTab.CONTROL && _uiState.value.stats == null && hasCredentials()) {
            refreshAllRemoteControl()
        }
    }

    fun updatePairingUri(value: String) {
        _uiState.update { it.copy(pairingUriInput = value, connectError = null, connectMessage = null) }
    }

    fun updateHostUrl(value: String) {
        _uiState.update { it.copy(hostUrlInput = value, connectError = null, connectMessage = null) }
    }

    fun updateToken(value: String) {
        _uiState.update { it.copy(tokenInput = value, connectError = null, connectMessage = null) }
    }

    fun handleIncomingPairingUri(rawUri: String, autoConnect: Boolean = true) {
        val parsed = PairingParser.parsePairingUri(rawUri).getOrElse { err ->
            _uiState.update {
                it.copy(
                    pairingUriInput = rawUri,
                    connectError = err.message ?: "Invalid pairing URI",
                    connectMessage = null,
                )
            }
            return
        }
        _uiState.update {
            it.copy(
                activeTab = CompanionTab.CONNECT,
                pairingUriInput = rawUri,
                hostUrlInput = parsed.baseUrl,
                tokenInput = parsed.token,
                connectError = null,
                connectMessage = "Parsed pairing link for ${parsed.baseUrl}",
            )
        }
        if (autoConnect) {
            testAndSaveConnection(persist = true)
        }
    }

    fun testAndSaveConnection(persist: Boolean = true) {
        val state = _uiState.value
        val validUrl = PairingParser.validateHttpBaseUrl(state.hostUrlInput).getOrElse { err ->
            _uiState.update { it.copy(connectError = err.message ?: "Invalid host URL", connectedPing = null) }
            return
        }
        val token = state.tokenInput.trim()
        if (token.isEmpty()) {
            _uiState.update { it.copy(connectError = "Bearer token is required", connectedPing = null) }
            return
        }

        _uiState.update { it.copy(isPinging = true, connectError = null, connectMessage = null) }
        viewModelScope.launch {
            val result = apiClient.ping(validUrl, token)
            result.fold(
                onSuccess = { ping ->
                    if (persist) {
                        store.saveCompanionConfig(validUrl, token)
                    }
                    _uiState.update {
                        it.copy(
                            isPinging = false,
                            hostUrlInput = validUrl,
                            tokenInput = token,
                            hasSavedToken = persist || it.hasSavedToken,
                            connectedPing = ping,
                            connectError = null,
                            connectMessage = if (persist) {
                                "Connected to ${ping.app} v${ping.version} (token stored in Android Keystore)"
                            } else {
                                "Connected to ${ping.app} v${ping.version}"
                            },
                        )
                    }
                },
                onFailure = { err ->
                    _uiState.update {
                        it.copy(
                            isPinging = false,
                            connectedPing = null,
                            connectError = err.message ?: "Failed to reach desktop companion",
                        )
                    }
                },
            )
        }
    }

    fun clearSavedConnection() {
        store.clearCompanionConfig()
        _uiState.update {
            it.copy(
                pairingUriInput = "",
                hostUrlInput = "",
                tokenInput = "",
                hasSavedToken = false,
                connectedPing = null,
                connectError = null,
                connectMessage = "Cleared saved companion credentials from Keystore",
                stats = null,
                workspaceEntries = emptyList(),
                terminals = emptyList(),
                terminalOutput = "",
            )
        }
    }

    fun refreshAllRemoteControl() {
        val (url, token) = credentialsOrReportControlError() ?: return
        _uiState.update { it.copy(isLoadingControl = true, controlError = null) }
        viewModelScope.launch {
            val statsRes = apiClient.getStats(url, token)
            val wsPath = _uiState.value.workspaceRoot.takeIf { it.isNotBlank() }
            val wsRes = apiClient.listWorkspace(url, token, wsPath)
            val termRes = apiClient.listTerminals(url, token)

            val terminals = termRes.getOrNull()?.terminals.orEmpty()
            val selectedId = _uiState.value.selectedTerminalId
                ?.takeIf { id -> terminals.any { it.id == id } }
                ?: terminals.firstOrNull { it.active }?.id
                ?: terminals.firstOrNull()?.id

            val outputRes = if (terminals.isNotEmpty()) {
                apiClient.getTerminalOutput(url, token, selectedId)
            } else {
                null
            }

            val firstError = listOfNotNull(
                statsRes.exceptionOrNull()?.message,
                wsRes.exceptionOrNull()?.message,
                termRes.exceptionOrNull()?.message,
                outputRes?.exceptionOrNull()?.message,
            ).firstOrNull()

            _uiState.update { current ->
                current.copy(
                    isLoadingControl = false,
                    controlError = firstError,
                    stats = statsRes.getOrNull()?.stats ?: current.stats,
                    workspaceRoot = wsRes.getOrNull()?.root ?: current.workspaceRoot,
                    workspaceEntries = wsRes.getOrNull()?.entries ?: current.workspaceEntries,
                    terminals = terminals,
                    selectedTerminalId = selectedId,
                    terminalOutput = outputRes?.getOrNull()?.buffer ?: current.terminalOutput,
                )
            }
        }
    }

    fun trimDesktopRam() {
        val (url, token) = credentialsOrReportControlError() ?: return
        viewModelScope.launch {
            apiClient.trimRam(url, token).fold(
                onSuccess = {
                    _uiState.update { it.copy(controlNotice = "Requested desktop RAM trim", controlError = null) }
                    refreshAllRemoteControl()
                },
                onFailure = { err ->
                    _uiState.update { it.copy(controlError = err.message ?: "Trim RAM failed") }
                },
            )
        }
    }

    fun stopDesktopBackend() {
        val (url, token) = credentialsOrReportControlError() ?: return
        viewModelScope.launch {
            apiClient.stopBackend(url, token).fold(
                onSuccess = {
                    _uiState.update { it.copy(controlNotice = "Stopped Antigravity backend", controlError = null) }
                    refreshAllRemoteControl()
                },
                onFailure = { err ->
                    _uiState.update { it.copy(controlError = err.message ?: "Stop backend failed") }
                },
            )
        }
    }

    fun openWorkspaceDirectory(dirPath: String) {
        val (url, token) = credentialsOrReportControlError() ?: return
        val previousRoot = _uiState.value.workspaceRoot
        viewModelScope.launch {
            _uiState.update { it.copy(isLoadingControl = true, controlError = null) }
            apiClient.listWorkspace(url, token, dirPath).fold(
                onSuccess = { res ->
                    _uiState.update {
                        it.copy(
                            isLoadingControl = false,
                            pathHistory = if (previousRoot.isNotBlank() && previousRoot != res.root) {
                                it.pathHistory + previousRoot
                            } else {
                                it.pathHistory
                            },
                            workspaceRoot = res.root,
                            workspaceEntries = res.entries,
                        )
                    }
                },
                onFailure = { err ->
                    _uiState.update {
                        it.copy(isLoadingControl = false, controlError = err.message ?: "Failed to open directory")
                    }
                },
            )
        }
    }

    fun navigateWorkspaceUp() {
        val history = _uiState.value.pathHistory
        val target = history.lastOrNull() ?: return
        val (url, token) = credentialsOrReportControlError() ?: return
        viewModelScope.launch {
            _uiState.update { it.copy(isLoadingControl = true, controlError = null) }
            apiClient.listWorkspace(url, token, target).fold(
                onSuccess = { res ->
                    _uiState.update {
                        it.copy(
                            isLoadingControl = false,
                            pathHistory = history.dropLast(1),
                            workspaceRoot = res.root,
                            workspaceEntries = res.entries,
                        )
                    }
                },
                onFailure = { err ->
                    _uiState.update {
                        it.copy(isLoadingControl = false, controlError = err.message ?: "Failed to navigate up")
                    }
                },
            )
        }
    }

    fun openWorkspaceFile(filePath: String) {
        val (url, token) = credentialsOrReportControlError() ?: return
        viewModelScope.launch {
            _uiState.update { it.copy(isLoadingControl = true, controlError = null) }
            apiClient.readFile(url, token, filePath).fold(
                onSuccess = { file ->
                    _uiState.update { it.copy(isLoadingControl = false, openFile = file) }
                },
                onFailure = { err ->
                    _uiState.update {
                        it.copy(isLoadingControl = false, controlError = err.message ?: "Failed to read file")
                    }
                },
            )
        }
    }

    fun closeOpenFile() {
        _uiState.update { it.copy(openFile = null) }
    }

    fun selectTerminal(tabId: Long) {
        _uiState.update { it.copy(selectedTerminalId = tabId) }
        refreshTerminalOutput()
    }

    fun refreshTerminalOutput() {
        val (url, token) = credentialsOrReportControlError() ?: return
        val tabId = _uiState.value.selectedTerminalId
        viewModelScope.launch {
            apiClient.getTerminalOutput(url, token, tabId).fold(
                onSuccess = { res ->
                    _uiState.update { it.copy(terminalOutput = res.buffer, controlError = null) }
                },
                onFailure = { err ->
                    _uiState.update { it.copy(controlError = err.message ?: "Failed to fetch terminal output") }
                },
            )
        }
    }

    fun updateTerminalCommandInput(value: String) {
        _uiState.update { it.copy(terminalCommandInput = value) }
    }

    fun sendTerminalCommand() {
        val (url, token) = credentialsOrReportControlError() ?: return
        val cmd = _uiState.value.terminalCommandInput
        if (cmd.isBlank()) return
        val tabId = _uiState.value.selectedTerminalId
        viewModelScope.launch {
            apiClient.sendTerminalInput(
                url,
                token,
                TerminalInputRequest(tabId = tabId, text = cmd, key = "enter"),
            ).fold(
                onSuccess = {
                    _uiState.update { it.copy(terminalCommandInput = "", controlError = null) }
                    refreshTerminalOutput()
                },
                onFailure = { err ->
                    _uiState.update { it.copy(controlError = err.message ?: "Failed to send command") }
                },
            )
        }
    }

    fun sendTerminalKey(keyName: String) {
        val (url, token) = credentialsOrReportControlError() ?: return
        val tabId = _uiState.value.selectedTerminalId
        viewModelScope.launch {
            apiClient.sendTerminalInput(
                url,
                token,
                TerminalInputRequest(tabId = tabId, key = keyName),
            ).fold(
                onSuccess = {
                    refreshTerminalOutput()
                },
                onFailure = { err ->
                    _uiState.update { it.copy(controlError = err.message ?: "Failed to send key") }
                },
            )
        }
    }

    // --- BYOK Chat ---

    fun setChatMode(mode: ChatMode) {
        _uiState.update { it.copy(chatMode = mode, byokNotice = null) }
    }

    fun selectByokProvider(provider: ByokProvider) {
        val prev = _uiState.value.byokProvider
        val currentEndpoint = _uiState.value.byokEndpoint
        val currentModel = _uiState.value.byokModel
        _uiState.update {
            it.copy(
                byokProvider = provider,
                byokEndpoint = if (currentEndpoint.isBlank() || currentEndpoint == prev.defaultEndpoint) {
                    provider.defaultEndpoint
                } else {
                    currentEndpoint
                },
                byokModel = if (currentModel.isBlank() || currentModel == prev.defaultModel) {
                    provider.defaultModel
                } else {
                    currentModel
                },
                byokNotice = null,
            )
        }
    }

    fun updateByokEndpoint(value: String) {
        _uiState.update { it.copy(byokEndpoint = value, byokNotice = null) }
    }

    fun updateByokModel(value: String) {
        _uiState.update { it.copy(byokModel = value, byokNotice = null) }
    }

    fun updateByokApiKey(value: String) {
        _uiState.update { it.copy(byokApiKeyInput = value, byokNotice = null) }
    }

    fun updateDesktopProfileId(value: String) {
        _uiState.update { it.copy(desktopProfileIdInput = value) }
    }

    fun updateSystemPrompt(value: String) {
        _uiState.update { it.copy(systemPromptInput = value) }
    }

    fun updateChatPrompt(value: String) {
        _uiState.update { it.copy(chatPromptInput = value) }
    }

    fun saveByokSettings() {
        val state = _uiState.value
        val endpoint = state.byokEndpoint.trim().ifBlank { state.byokProvider.defaultEndpoint }
        val validatedEndpoint = PairingParser.validateHttpBaseUrl(endpoint).getOrElse { err ->
            _uiState.update { it.copy(byokNotice = err.message ?: "Invalid endpoint URL") }
            return
        }
        val config = StoredByokConfig(
            provider = state.byokProvider,
            endpoint = validatedEndpoint,
            model = state.byokModel.trim().ifBlank { state.byokProvider.defaultModel },
            apiKey = state.byokApiKeyInput.trim(),
            desktopProfileId = state.desktopProfileIdInput.trim(),
        )
        store.saveByokConfig(config)
        _uiState.update {
            it.copy(
                byokEndpoint = config.endpoint,
                byokModel = config.model,
                byokNotice = "BYOK settings saved securely in Android Keystore",
            )
        }
    }

    fun clearByokKey() {
        store.clearByokApiKey()
        _uiState.update {
            it.copy(
                byokApiKeyInput = "",
                byokNotice = "Cleared mobile BYOK API key from Keystore",
            )
        }
    }

    fun clearChatHistory() {
        _uiState.update { it.copy(messages = emptyList()) }
    }

    fun sendChatMessage() {
        val state = _uiState.value
        val prompt = state.chatPromptInput.trim()
        if (prompt.isEmpty() || state.isSendingChat) return

        val priorHistory = state.messages
        val userMsg = ChatMessage(
            id = UUID.randomUUID().toString(),
            role = "user",
            content = prompt,
        )
        _uiState.update {
            it.copy(
                chatPromptInput = "",
                isSendingChat = true,
                messages = it.messages + userMsg,
            )
        }

        viewModelScope.launch {
            if (state.chatMode == ChatMode.DESKTOP_RELAY) {
                val validUrl = PairingParser.validateHttpBaseUrl(state.hostUrlInput).getOrNull()
                val token = state.tokenInput.trim()
                if (validUrl == null || token.isEmpty()) {
                    appendAssistantError("Connect to your Desktop AeroCode instance first (or switch to Direct Mobile BYOK).")
                    return@launch
                }
                val result = apiClient.relayChat(
                    baseUrl = validUrl,
                    token = token,
                    request = RelayChatRequest(
                        profileId = state.desktopProfileIdInput.trim().ifBlank { null },
                        prompt = prompt,
                        systemPrompt = state.systemPromptInput.trim().ifBlank { null },
                    ),
                )
                result.fold(
                    onSuccess = { res ->
                        if (res.ok && !res.content.isNullOrBlank()) {
                            appendAssistantMessage(
                                content = res.content,
                                sourceLabel = "Desktop Relay${res.model?.let { " · $it" } ?: ""}",
                            )
                        } else {
                            appendAssistantError(res.error ?: "Desktop relay returned an empty response")
                        }
                    },
                    onFailure = { err ->
                        appendAssistantError(err.message ?: "Desktop relay request failed")
                    },
                )
            } else {
                val result = directByokClient.sendDirectMessage(
                    provider = state.byokProvider,
                    endpoint = state.byokEndpoint,
                    model = state.byokModel,
                    apiKey = state.byokApiKeyInput,
                    history = priorHistory,
                    prompt = prompt,
                    systemPrompt = state.systemPromptInput.trim().ifBlank { null },
                )
                result.fold(
                    onSuccess = { reply ->
                        appendAssistantMessage(
                            content = reply,
                            sourceLabel = "Direct · ${state.byokProvider.displayName} (${state.byokModel})",
                        )
                    },
                    onFailure = { err ->
                        appendAssistantError(err.message ?: "Direct BYOK request failed")
                    },
                )
            }
        }
    }

    private fun appendAssistantMessage(content: String, sourceLabel: String) {
        val msg = ChatMessage(
            id = UUID.randomUUID().toString(),
            role = "assistant",
            content = content,
            sourceLabel = sourceLabel,
        )
        _uiState.update { it.copy(isSendingChat = false, messages = it.messages + msg) }
    }

    private fun appendAssistantError(errorMessage: String) {
        val msg = ChatMessage(
            id = UUID.randomUUID().toString(),
            role = "error",
            content = errorMessage,
            sourceLabel = "Error",
        )
        _uiState.update { it.copy(isSendingChat = false, messages = it.messages + msg) }
    }

    private fun hasCredentials(): Boolean {
        val s = _uiState.value
        return s.hostUrlInput.isNotBlank() && s.tokenInput.isNotBlank()
    }

    private fun credentialsOrReportControlError(): Pair<String, String>? {
        val s = _uiState.value
        val valid = PairingParser.validateHttpBaseUrl(s.hostUrlInput).getOrElse {
            _uiState.update { st -> st.copy(controlError = "Not paired: configure Desktop Host URL in Connect tab") }
            return null
        }
        val token = s.tokenInput.trim()
        if (token.isEmpty()) {
            _uiState.update { st -> st.copy(controlError = "Not paired: missing Bearer token") }
            return null
        }
        return valid to token
    }
}
