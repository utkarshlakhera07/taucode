package app.aerocode.companion.network

import app.aerocode.companion.model.ActionResponse
import app.aerocode.companion.model.ApiErrorResponse
import app.aerocode.companion.model.FileResponse
import app.aerocode.companion.model.PairingParser
import app.aerocode.companion.model.PingResponse
import app.aerocode.companion.model.RelayChatRequest
import app.aerocode.companion.model.RelayChatResponse
import app.aerocode.companion.model.StatsResponse
import app.aerocode.companion.model.TerminalInputRequest
import app.aerocode.companion.model.TerminalInputResponse
import app.aerocode.companion.model.TerminalOutputResponse
import app.aerocode.companion.model.TerminalsResponse
import app.aerocode.companion.model.WorkspaceResponse
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.net.URLEncoder
import java.nio.charset.StandardCharsets
import java.util.concurrent.TimeUnit

class CompanionApiClient(
    private val httpClient: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(8, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS)
        .writeTimeout(15, TimeUnit.SECONDS)
        .build(),
) {
    @OptIn(ExperimentalSerializationApi::class)
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        explicitNulls = false
    }

    private val jsonMediaType = "application/json; charset=utf-8".toMediaType()

    suspend fun ping(baseUrl: String, token: String): Result<PingResponse> {
        return getJson(baseUrl, token, "/api/v1/ping") { body ->
            json.decodeFromString<PingResponse>(body)
        }
    }

    suspend fun getStats(baseUrl: String, token: String): Result<StatsResponse> {
        return getJson(baseUrl, token, "/api/v1/stats") { body ->
            json.decodeFromString<StatsResponse>(body)
        }
    }

    suspend fun listWorkspace(baseUrl: String, token: String, path: String? = null): Result<WorkspaceResponse> {
        val query = if (!path.isNullOrBlank()) {
            "?path=${encodeQuery(path)}"
        } else {
            ""
        }
        return getJson(baseUrl, token, "/api/v1/workspace$query") { body ->
            json.decodeFromString<WorkspaceResponse>(body)
        }
    }

    suspend fun readFile(baseUrl: String, token: String, path: String): Result<FileResponse> {
        val query = "?path=${encodeQuery(path)}"
        return getJson(baseUrl, token, "/api/v1/file$query") { body ->
            json.decodeFromString<FileResponse>(body)
        }
    }

    suspend fun listTerminals(baseUrl: String, token: String): Result<TerminalsResponse> {
        return getJson(baseUrl, token, "/api/v1/terminals") { body ->
            json.decodeFromString<TerminalsResponse>(body)
        }
    }

    suspend fun getTerminalOutput(
        baseUrl: String,
        token: String,
        tabId: Long? = null,
        lines: Int = 160,
    ): Result<TerminalOutputResponse> {
        val params = buildList {
            if (tabId != null) add("tabId=$tabId")
            add("lines=$lines")
        }.joinToString("&")
        return getJson(baseUrl, token, "/api/v1/terminals/output?$params") { body ->
            json.decodeFromString<TerminalOutputResponse>(body)
        }
    }

    suspend fun sendTerminalInput(
        baseUrl: String,
        token: String,
        request: TerminalInputRequest,
    ): Result<TerminalInputResponse> {
        return postJson(baseUrl, token, "/api/v1/terminals/input", json.encodeToString(request)) { body ->
            json.decodeFromString<TerminalInputResponse>(body)
        }
    }

    suspend fun relayChat(
        baseUrl: String,
        token: String,
        request: RelayChatRequest,
    ): Result<RelayChatResponse> {
        return postJson(baseUrl, token, "/api/v1/chat", json.encodeToString(request)) { body ->
            json.decodeFromString<RelayChatResponse>(body)
        }
    }

    suspend fun trimRam(baseUrl: String, token: String): Result<ActionResponse> {
        return postJson(baseUrl, token, "/api/v1/actions/trim-ram", "{}") { body ->
            json.decodeFromString<ActionResponse>(body)
        }
    }

    suspend fun stopBackend(baseUrl: String, token: String): Result<ActionResponse> {
        return postJson(baseUrl, token, "/api/v1/actions/stop-backend", "{}") { body ->
            json.decodeFromString<ActionResponse>(body)
        }
    }

    private suspend fun <T> getJson(
        baseUrl: String,
        token: String,
        pathAndQuery: String,
        decode: (String) -> T,
    ): Result<T> = executeRequest(baseUrl, token, pathAndQuery, method = "GET", payload = null, decode = decode)

    private suspend fun <T> postJson(
        baseUrl: String,
        token: String,
        pathAndQuery: String,
        payload: String,
        decode: (String) -> T,
    ): Result<T> = executeRequest(baseUrl, token, pathAndQuery, method = "POST", payload = payload, decode = decode)

    private suspend fun <T> executeRequest(
        baseUrl: String,
        token: String,
        pathAndQuery: String,
        method: String,
        payload: String?,
        decode: (String) -> T,
    ): Result<T> = withContext(Dispatchers.IO) {
        val validUrl = PairingParser.validateHttpBaseUrl(baseUrl).getOrElse {
            return@withContext Result.failure(it)
        }
        val cleanToken = token.trim()
        if (cleanToken.isEmpty()) {
            return@withContext Result.failure(IllegalArgumentException("Bearer token is required"))
        }

        val requestBuilder = Request.Builder()
            .url("$validUrl$pathAndQuery")
            .header("Authorization", "Bearer $cleanToken")
            .header("Accept", "application/json")

        if (method == "POST") {
            requestBuilder.post((payload ?: "{}").toRequestBody(jsonMediaType))
        } else {
            requestBuilder.get()
        }

        runCatching {
            httpClient.newCall(requestBuilder.build()).execute().use { response ->
                val rawBody = response.body?.string().orEmpty()
                if (!response.isSuccessful) {
                    val serverError = runCatching {
                        json.decodeFromString<ApiErrorResponse>(rawBody).error
                    }.getOrNull()
                    val detail = serverError?.takeIf { it.isNotBlank() }
                        ?: "HTTP ${response.code} ${response.message}"
                    throw IllegalStateException(detail)
                }
                decode(rawBody)
            }
        }
    }

    private fun encodeQuery(value: String): String {
        return URLEncoder.encode(value, StandardCharsets.UTF_8.name())
    }
}
