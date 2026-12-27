package app.aerocode.companion.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class ApiErrorResponse(
    val ok: Boolean = false,
    val error: String? = null,
)

@Serializable
data class PingResponse(
    val ok: Boolean = false,
    val app: String = "AeroCode",
    val version: String = "",
    val port: Int = 8787,
    val error: String? = null,
)

@Serializable
data class LocalUsageSummaryDto(
    val exists: Boolean = false,
    val path: String? = null,
    val conversations: Long = 0,
    val files: Long = 0,
    @SerialName("total_bytes") val totalBytes: Long = 0,
    @SerialName("last_modified_unix_secs") val lastModifiedUnixSecs: Long? = null,
    val truncated: Boolean = false,
)

@Serializable
data class RuntimeStatsDto(
    @SerialName("app_pid") val appPid: Long = 0,
    @SerialName("app_rss_bytes") val appRssBytes: Long? = null,
    @SerialName("backend_running") val backendRunning: Boolean = false,
    @SerialName("backend_pid") val backendPid: Long? = null,
    @SerialName("backend_rss_bytes") val backendRssBytes: Long? = null,
    @SerialName("backend_workspace") val backendWorkspace: String? = null,
    @SerialName("system_total_bytes") val systemTotalBytes: Long? = null,
    @SerialName("system_available_bytes") val systemAvailableBytes: Long? = null,
    @SerialName("system_memory_load_pct") val systemMemoryLoadPct: Int? = null,
    @SerialName("browser_open") val browserOpen: Boolean = false,
    @SerialName("companion_running") val companionRunning: Boolean = false,
    @SerialName("local_usage") val localUsage: LocalUsageSummaryDto = LocalUsageSummaryDto(),
)

@Serializable
data class StatsResponse(
    val ok: Boolean = false,
    val stats: RuntimeStatsDto? = null,
    val error: String? = null,
)

@Serializable
data class WorkspaceEntryDto(
    val name: String,
    val path: String,
    @SerialName("is_dir") val isDir: Boolean = false,
    val size: Long = 0,
)

@Serializable
data class WorkspaceResponse(
    val ok: Boolean = false,
    val root: String = "",
    val entries: List<WorkspaceEntryDto> = emptyList(),
    val error: String? = null,
)

@Serializable
data class FileResponse(
    val ok: Boolean = false,
    val path: String = "",
    val content: String = "",
    val size: Long = 0,
    val truncated: Boolean = false,
    val error: String? = null,
)

@Serializable
data class TerminalTabDto(
    val id: Long,
    val title: String,
    val cwd: String? = null,
    val active: Boolean = false,
    val activeLeafId: Long? = null,
)

@Serializable
data class TerminalsResponse(
    val ok: Boolean = false,
    val terminals: List<TerminalTabDto> = emptyList(),
    val error: String? = null,
)

@Serializable
data class TerminalOutputResponse(
    val ok: Boolean = false,
    val tabId: Long = 0,
    val leafId: Long = 0,
    val title: String = "",
    val buffer: String = "",
    val linesCount: Int = 0,
    val error: String? = null,
)

@Serializable
data class TerminalInputRequest(
    val tabId: Long? = null,
    val text: String? = null,
    val key: String? = null,
)

@Serializable
data class TerminalInputResponse(
    val ok: Boolean = false,
    val tabId: Long = 0,
    val leafId: Long = 0,
    val bytesWritten: Int = 0,
    val error: String? = null,
)

@Serializable
data class RelayChatRequest(
    @SerialName("profile_id") val profileId: String? = null,
    val prompt: String,
    @SerialName("system_prompt") val systemPrompt: String? = null,
)

@Serializable
data class RelayChatResponse(
    val ok: Boolean = false,
    val content: String? = null,
    val model: String? = null,
    val error: String? = null,
)

@Serializable
data class ActionResponse(
    val ok: Boolean = false,
    val error: String? = null,
)
