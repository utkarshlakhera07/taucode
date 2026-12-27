package app.aerocode.companion

import app.aerocode.companion.model.RelayChatRequest
import app.aerocode.companion.model.TerminalInputRequest
import app.aerocode.companion.network.CompanionApiClient
import kotlinx.coroutines.test.runTest
import okhttp3.mockwebserver.MockResponse
import okhttp3.mockwebserver.MockWebServer
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

class CompanionApiClientTest {
    private lateinit var server: MockWebServer
    private lateinit var client: CompanionApiClient
    private lateinit var baseUrl: String

    @Before
    fun setUp() {
        server = MockWebServer()
        server.start()
        baseUrl = server.url("/").toString().trimEnd('/')
        client = CompanionApiClient()
    }

    @After
    fun tearDown() {
        server.shutdown()
    }

    @Test
    fun `ping sends bearer auth header and parses response`() = runTest {
        server.enqueue(
            MockResponse()
                .setResponseCode(200)
                .setBody("""{"ok":true,"app":"AeroCode","version":"1.0.19","port":8787}""")
        )

        val result = client.ping(baseUrl, "secret-token-123").getOrThrow()
        assertTrue(result.ok)
        assertEquals("AeroCode", result.app)
        assertEquals("1.0.19", result.version)

        val recorded = server.takeRequest()
        assertEquals("Bearer secret-token-123", recorded.getHeader("Authorization"))
        assertEquals("/api/v1/ping", recorded.path)
    }

    @Test
    fun `stats and relay chat decode server payloads`() = runTest {
        server.enqueue(
            MockResponse()
                .setResponseCode(200)
                .setBody(
                    """{"ok":true,"stats":{"app_pid":101,"app_rss_bytes":104857600,"backend_running":true,"backend_pid":202,"backend_rss_bytes":209715200,"system_memory_load_pct":45,"browser_open":false,"companion_running":true,"local_usage":{"exists":true,"conversations":3,"files":12,"total_bytes":4096,"truncated":false}}}"""
                )
        )
        server.enqueue(
            MockResponse()
                .setResponseCode(200)
                .setBody("""{"ok":true,"content":"Fixed test","model":"claude-sonnet-4","error":null}""")
        )

        val stats = client.getStats(baseUrl, "tok").getOrThrow()
        assertTrue(stats.ok)
        assertEquals(101L, stats.stats?.appPid)
        assertEquals(3L, stats.stats?.localUsage?.conversations)

        val chat = client.relayChat(baseUrl, "tok", RelayChatRequest(prompt = "Help")).getOrThrow()
        assertTrue(chat.ok)
        assertEquals("Fixed test", chat.content)
        assertEquals("claude-sonnet-4", chat.model)
    }

    @Test
    fun `unauthorized 401 returns failure with server message`() = runTest {
        server.enqueue(
            MockResponse()
                .setResponseCode(401)
                .setBody("""{"ok":false,"error":"Unauthorized"}""")
        )

        val res = client.sendTerminalInput(baseUrl, "bad-token", TerminalInputRequest(text = "ls", key = "enter"))
        assertTrue(res.isFailure)
        assertEquals("Unauthorized", res.exceptionOrNull()?.message)
    }
}
