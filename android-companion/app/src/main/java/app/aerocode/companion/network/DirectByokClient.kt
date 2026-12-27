package app.aerocode.companion.network

import app.aerocode.companion.model.ByokPayloadBuilder
import app.aerocode.companion.model.ByokProvider
import app.aerocode.companion.model.ChatMessage
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.util.concurrent.TimeUnit

class DirectByokClient(
    private val httpClient: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(90, TimeUnit.SECONDS)
        .writeTimeout(30, TimeUnit.SECONDS)
        .build(),
) {
    private val jsonMediaType = "application/json; charset=utf-8".toMediaType()

    suspend fun sendDirectMessage(
        provider: ByokProvider,
        endpoint: String,
        model: String,
        apiKey: String,
        history: List<ChatMessage>,
        prompt: String,
        systemPrompt: String? = null,
    ): Result<String> = withContext(Dispatchers.IO) {
        val built = ByokPayloadBuilder.buildRequest(
            provider = provider,
            endpointInput = endpoint,
            modelInput = model,
            apiKey = apiKey,
            history = history,
            prompt = prompt,
            systemPrompt = systemPrompt,
        ).getOrElse { return@withContext Result.failure(it) }

        val requestBuilder = Request.Builder()
            .url(built.url)
            .post(built.jsonBody.toRequestBody(jsonMediaType))

        built.headers.forEach { (name, value) ->
            requestBuilder.header(name, value)
        }

        runCatching {
            httpClient.newCall(requestBuilder.build()).execute().use { response ->
                val rawBody = response.body?.string().orEmpty()
                if (!response.isSuccessful) {
                    val parsedErr = ByokPayloadBuilder.extractResponseText(provider, rawBody).exceptionOrNull()?.message
                    val detail = parsedErr?.takeIf { it.isNotBlank() }
                        ?: "HTTP ${response.code}: ${rawBody.take(280)}"
                    throw IllegalStateException(detail)
                }
                ByokPayloadBuilder.extractResponseText(provider, rawBody).getOrThrow()
            }
        }
    }
}
