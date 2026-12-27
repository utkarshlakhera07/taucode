package app.aerocode.companion.model

import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.net.URLEncoder
import java.nio.charset.StandardCharsets

enum class ByokProvider(
    val id: String,
    val displayName: String,
    val defaultEndpoint: String,
    val defaultModel: String,
) {
    ANTHROPIC(
        id = "anthropic",
        displayName = "Anthropic (Claude)",
        defaultEndpoint = "https://api.anthropic.com",
        defaultModel = "claude-sonnet-4-20250514",
    ),
    OPENAI(
        id = "openai",
        displayName = "OpenAI",
        defaultEndpoint = "https://api.openai.com/v1",
        defaultModel = "gpt-4o",
    ),
    GEMINI(
        id = "gemini",
        displayName = "Google Gemini",
        defaultEndpoint = "https://generativelanguage.googleapis.com",
        defaultModel = "gemini-2.5-flash",
    ),
    OPENAI_COMPATIBLE(
        id = "openai-compatible",
        displayName = "OpenAI-Compatible",
        defaultEndpoint = "https://api.openai.com/v1",
        defaultModel = "gpt-4o-mini",
    );

    companion object {
        fun fromId(id: String?): ByokProvider {
            return entries.firstOrNull { it.id.equals(id, ignoreCase = true) } ?: OPENAI
        }
    }
}

enum class ChatMode {
    DESKTOP_RELAY,
    DIRECT_MOBILE_BYOK,
}

data class ChatMessage(
    val id: String,
    val role: String, // "user" | "assistant" | "error"
    val content: String,
    val sourceLabel: String = "",
)

@Serializable
data class OpenAiMessageDto(
    val role: String,
    val content: String,
)

@Serializable
data class OpenAiChatRequestDto(
    val model: String,
    val messages: List<OpenAiMessageDto>,
    val stream: Boolean = false,
)

@Serializable
data class AnthropicMessageDto(
    val role: String,
    val content: String,
)

@Serializable
data class AnthropicMessagesRequestDto(
    val model: String,
    @SerialName("max_tokens") val maxTokens: Int = 2048,
    val system: String? = null,
    val messages: List<AnthropicMessageDto>,
    val stream: Boolean = false,
)

@Serializable
data class GeminiPartDto(
    val text: String,
)

@Serializable
data class GeminiContentDto(
    val role: String? = null,
    val parts: List<GeminiPartDto>,
)

@Serializable
data class GeminiGenerateRequestDto(
    val contents: List<GeminiContentDto>,
    @SerialName("systemInstruction") val systemInstruction: GeminiContentDto? = null,
)

data class BuiltByokRequest(
    val url: String,
    val headers: Map<String, String>,
    val jsonBody: String,
)

object ByokPayloadBuilder {
    @OptIn(ExperimentalSerializationApi::class)
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        explicitNulls = false
    }

    fun buildRequest(
        provider: ByokProvider,
        endpointInput: String,
        modelInput: String,
        apiKey: String,
        history: List<ChatMessage>,
        prompt: String,
        systemPrompt: String? = null,
    ): Result<BuiltByokRequest> {
        val rawEndpoint = endpointInput.trim().ifEmpty { provider.defaultEndpoint }
        val baseUrl = PairingParser.validateHttpBaseUrl(rawEndpoint).getOrElse {
            return Result.failure(it)
        }
        val model = modelInput.trim().ifEmpty { provider.defaultModel }
        val trimmedKey = apiKey.trim()
        if (trimmedKey.isEmpty()) {
            return Result.failure(IllegalArgumentException("API key is required for direct mobile BYOK"))
        }

        val conversationTurns = history
            .filter { it.role == "user" || it.role == "assistant" }
            .takeLast(12)

        return when (provider) {
            ByokProvider.ANTHROPIC -> {
                val url = if (baseUrl.endsWith("/v1/messages")) {
                    baseUrl
                } else if (baseUrl.endsWith("/v1")) {
                    "$baseUrl/messages"
                } else {
                    "$baseUrl/v1/messages"
                }
                val messages = conversationTurns.map {
                    AnthropicMessageDto(role = it.role, content = it.content)
                } + AnthropicMessageDto(role = "user", content = prompt)

                val body = json.encodeToString(
                    AnthropicMessagesRequestDto(
                        model = model,
                        maxTokens = 2048,
                        system = systemPrompt?.takeIf { it.isNotBlank() },
                        messages = messages,
                        stream = false,
                    )
                )
                val headers = mapOf(
                    "x-api-key" to trimmedKey,
                    "anthropic-version" to "2023-06-01",
                    "content-type" to "application/json",
                )
                Result.success(BuiltByokRequest(url = url, headers = headers, jsonBody = body))
            }

            ByokProvider.OPENAI, ByokProvider.OPENAI_COMPATIBLE -> {
                val url = when {
                    baseUrl.endsWith("/chat/completions") -> baseUrl
                    baseUrl.endsWith("/v1") -> "$baseUrl/chat/completions"
                    else -> "$baseUrl/v1/chat/completions"
                }
                val messages = buildList {
                    if (!systemPrompt.isNullOrBlank()) {
                        add(OpenAiMessageDto(role = "system", content = systemPrompt))
                    }
                    conversationTurns.forEach {
                        add(OpenAiMessageDto(role = it.role, content = it.content))
                    }
                    add(OpenAiMessageDto(role = "user", content = prompt))
                }
                val body = json.encodeToString(
                    OpenAiChatRequestDto(
                        model = model,
                        messages = messages,
                        stream = false,
                    )
                )
                val headers = mapOf(
                    "Authorization" to "Bearer $trimmedKey",
                    "content-type" to "application/json",
                )
                Result.success(BuiltByokRequest(url = url, headers = headers, jsonBody = body))
            }

            ByokProvider.GEMINI -> {
                val encodedModel = URLEncoder.encode(model, StandardCharsets.UTF_8.name())
                val root = baseUrl.removeSuffix("/v1beta").removeSuffix("/v1")
                val url = "$root/v1beta/models/$encodedModel:generateContent"

                val contents = conversationTurns.map { turn ->
                    val geminiRole = if (turn.role == "assistant") "model" else "user"
                    GeminiContentDto(role = geminiRole, parts = listOf(GeminiPartDto(turn.content)))
                } + GeminiContentDto(role = "user", parts = listOf(GeminiPartDto(prompt)))

                val sysInstruction = systemPrompt?.takeIf { it.isNotBlank() }?.let {
                    GeminiContentDto(parts = listOf(GeminiPartDto(it)))
                }

                val body = json.encodeToString(
                    GeminiGenerateRequestDto(
                        contents = contents,
                        systemInstruction = sysInstruction,
                    )
                )
                val headers = mapOf(
                    "x-goog-api-key" to trimmedKey,
                    "content-type" to "application/json",
                )
                Result.success(BuiltByokRequest(url = url, headers = headers, jsonBody = body))
            }
        }
    }

    fun extractResponseText(provider: ByokProvider, rawJson: String): Result<String> {
        return runCatching {
            val root: JsonObject = json.parseToJsonElement(rawJson).jsonObject
            root["error"]?.let { errElement ->
                val message = runCatching {
                    errElement.jsonObject["message"]?.jsonPrimitive?.contentOrNull
                }.getOrNull() ?: errElement.toString()
                throw IllegalStateException(message)
            }

            when (provider) {
                ByokProvider.ANTHROPIC -> {
                    val blocks = root["content"]?.jsonArray.orEmpty()
                    val text = blocks.mapNotNull { block ->
                        block.jsonObject["text"]?.jsonPrimitive?.contentOrNull
                    }.joinToString("\n")
                    text.ifEmpty { throw IllegalStateException("Empty Anthropic response") }
                }

                ByokProvider.OPENAI, ByokProvider.OPENAI_COMPATIBLE -> {
                    val choices = root["choices"]?.jsonArray.orEmpty()
                    val first = choices.firstOrNull()?.jsonObject
                        ?: throw IllegalStateException("No choices in OpenAI response")
                    val content = first["message"]?.jsonObject?.get("content")?.jsonPrimitive?.contentOrNull
                        ?: throw IllegalStateException("Missing message content in OpenAI response")
                    content
                }

                ByokProvider.GEMINI -> {
                    val candidates = root["candidates"]?.jsonArray.orEmpty()
                    val first = candidates.firstOrNull()?.jsonObject
                        ?: throw IllegalStateException("No candidates in Gemini response")
                    val parts = first["content"]?.jsonObject?.get("parts")?.jsonArray.orEmpty()
                    val text = parts.mapNotNull { part ->
                        part.jsonObject["text"]?.jsonPrimitive?.contentOrNull
                    }.joinToString("\n")
                    text.ifEmpty { throw IllegalStateException("Empty Gemini response") }
                }
            }
        }
    }
}
