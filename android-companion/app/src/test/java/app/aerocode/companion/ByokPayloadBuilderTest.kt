package app.aerocode.companion

import app.aerocode.companion.model.ByokPayloadBuilder
import app.aerocode.companion.model.ByokProvider
import app.aerocode.companion.model.ChatMessage
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ByokPayloadBuilderTest {

    private val json = Json { ignoreUnknownKeys = true }

    @Test
    fun `builds anthropic request payload and extracts text`() {
        val built = ByokPayloadBuilder.buildRequest(
            provider = ByokProvider.ANTHROPIC,
            endpointInput = "https://api.anthropic.com",
            modelInput = "claude-sonnet-4-20250514",
            apiKey = "sk-ant-test-key",
            history = listOf(
                ChatMessage("1", "user", "Hi"),
                ChatMessage("2", "assistant", "Hello!"),
            ),
            prompt = "Summarize this",
            systemPrompt = "Be concise",
        ).getOrThrow()

        assertEquals("https://api.anthropic.com/v1/messages", built.url)
        assertEquals("sk-ant-test-key", built.headers["x-api-key"])
        assertEquals("2023-06-01", built.headers["anthropic-version"])

        val obj = json.parseToJsonElement(built.jsonBody).jsonObject
        assertEquals("claude-sonnet-4-20250514", obj["model"]?.jsonPrimitive?.content)
        assertEquals("Be concise", obj["system"]?.jsonPrimitive?.content)
        assertEquals(3, obj["messages"]?.jsonArray?.size)

        val parsed = ByokPayloadBuilder.extractResponseText(
            ByokProvider.ANTHROPIC,
            """{"content":[{"type":"text","text":"Done!"}]}""",
        ).getOrThrow()
        assertEquals("Done!", parsed)
    }

    @Test
    fun `builds openai compatible request payload and extracts text`() {
        val built = ByokPayloadBuilder.buildRequest(
            provider = ByokProvider.OPENAI_COMPATIBLE,
            endpointInput = "http://192.168.1.5:11434/v1",
            modelInput = "qwen2.5-coder",
            apiKey = "local-token",
            history = emptyList(),
            prompt = "Write a Rust test",
            systemPrompt = "Expert engineer",
        ).getOrThrow()

        assertEquals("http://192.168.1.5:11434/v1/chat/completions", built.url)
        assertEquals("Bearer local-token", built.headers["Authorization"])

        val obj = json.parseToJsonElement(built.jsonBody).jsonObject
        assertEquals("qwen2.5-coder", obj["model"]?.jsonPrimitive?.content)
        val messages = obj["messages"]?.jsonArray!!
        assertEquals(2, messages.size)
        assertEquals("system", messages[0].jsonObject["role"]?.jsonPrimitive?.content)
        assertEquals("user", messages[1].jsonObject["role"]?.jsonPrimitive?.content)

        val parsed = ByokPayloadBuilder.extractResponseText(
            ByokProvider.OPENAI,
            """{"choices":[{"message":{"role":"assistant","content":"fn test_ok() {}"}}]}""",
        ).getOrThrow()
        assertEquals("fn test_ok() {}", parsed)
    }

    @Test
    fun `builds gemini request payload without leaking api key in url`() {
        val built = ByokPayloadBuilder.buildRequest(
            provider = ByokProvider.GEMINI,
            endpointInput = "https://generativelanguage.googleapis.com",
            modelInput = "gemini-2.5-flash",
            apiKey = "AIzaTestSecret123",
            history = listOf(ChatMessage("1", "assistant", "Ready")),
            prompt = "Check memory",
            systemPrompt = null,
        ).getOrThrow()

        assertEquals(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent",
            built.url,
        )
        assertFalse(built.url.contains("AIzaTestSecret123"))
        assertEquals("AIzaTestSecret123", built.headers["x-goog-api-key"])

        val obj = json.parseToJsonElement(built.jsonBody).jsonObject
        val contents = obj["contents"]?.jsonArray!!
        assertEquals(2, contents.size)
        assertEquals("model", contents[0].jsonObject["role"]?.jsonPrimitive?.content)
        assertEquals("user", contents[1].jsonObject["role"]?.jsonPrimitive?.content)

        val parsed = ByokPayloadBuilder.extractResponseText(
            ByokProvider.GEMINI,
            """{"candidates":[{"content":{"parts":[{"text":"Memory looks healthy."}]}}]}""",
        ).getOrThrow()
        assertEquals("Memory looks healthy.", parsed)
    }

    @Test
    fun `rejects missing api key or non-http endpoint`() {
        assertTrue(
            ByokPayloadBuilder.buildRequest(
                provider = ByokProvider.OPENAI,
                endpointInput = "https://api.openai.com/v1",
                modelInput = "gpt-4o",
                apiKey = "   ",
                history = emptyList(),
                prompt = "Hello",
            ).isFailure
        )
        assertTrue(
            ByokPayloadBuilder.buildRequest(
                provider = ByokProvider.OPENAI,
                endpointInput = "file:///tmp/bad",
                modelInput = "gpt-4o",
                apiKey = "sk-test",
                history = emptyList(),
                prompt = "Hello",
            ).isFailure
        )
    }
}
