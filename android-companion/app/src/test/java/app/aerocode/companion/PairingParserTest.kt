package app.aerocode.companion

import app.aerocode.companion.model.PairingParser
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PairingParserTest {

    @Test
    fun `parses valid aerocode pairing uri`() {
        val result = PairingParser.parsePairingUri(
            "aerocode://pair?host=192.168.1.42&port=8787&token=0123456789abcdef"
        )
        assertTrue(result.isSuccess)
        val config = result.getOrThrow()
        assertEquals("http://192.168.1.42:8787", config.baseUrl)
        assertEquals("0123456789abcdef", config.token)
    }

    @Test
    fun `parses url encoded token and https scheme`() {
        val result = PairingParser.parsePairingUri(
            "aerocode://pair?host=dev.local&port=9443&token=tok%2B123%3D&scheme=https"
        )
        assertTrue(result.isSuccess)
        val config = result.getOrThrow()
        assertEquals("https://dev.local:9443", config.baseUrl)
        assertEquals("tok+123=", config.token)
    }

    @Test
    fun `rejects invalid scheme and pairing host`() {
        assertTrue(PairingParser.parsePairingUri("http://pair?host=127.0.0.1&port=8787&token=abc").isFailure)
        assertTrue(PairingParser.parsePairingUri("aerocode://other?host=127.0.0.1&port=8787&token=abc").isFailure)
        assertTrue(PairingParser.parsePairingUri("").isFailure)
    }

    @Test
    fun `rejects invalid ports`() {
        assertTrue(PairingParser.parsePairingUri("aerocode://pair?host=127.0.0.1&port=0&token=abc").isFailure)
        assertTrue(PairingParser.parsePairingUri("aerocode://pair?host=127.0.0.1&port=65536&token=abc").isFailure)
        assertTrue(PairingParser.parsePairingUri("aerocode://pair?host=127.0.0.1&port=-5&token=abc").isFailure)
        assertTrue(PairingParser.parsePairingUri("aerocode://pair?host=127.0.0.1&port=notaport&token=abc").isFailure)
    }

    @Test
    fun `rejects missing token or suspicious host`() {
        assertTrue(PairingParser.parsePairingUri("aerocode://pair?host=127.0.0.1&port=8787").isFailure)
        assertTrue(PairingParser.parsePairingUri("aerocode://pair?host=user@127.0.0.1&port=8787&token=abc").isFailure)
        assertTrue(PairingParser.parsePairingUri("aerocode://pair?port=8787&token=abc").isFailure)
    }

    @Test
    fun `validates http and https urls and rejects unsafe schemes`() {
        assertEquals(
            "http://192.168.1.10:8787",
            PairingParser.validateHttpBaseUrl("  http://192.168.1.10:8787/  ").getOrThrow(),
        )
        assertEquals(
            "https://api.anthropic.com",
            PairingParser.validateHttpBaseUrl("https://api.anthropic.com/").getOrThrow(),
        )

        assertTrue(PairingParser.validateHttpBaseUrl("javascript:alert(1)").isFailure)
        assertTrue(PairingParser.validateHttpBaseUrl("file:///etc/passwd").isFailure)
        assertTrue(PairingParser.validateHttpBaseUrl("ftp://example.com").isFailure)
        assertTrue(PairingParser.validateHttpBaseUrl("http://user:pass@127.0.0.1:8787").isFailure)
        assertTrue(PairingParser.validateHttpBaseUrl("").isFailure)
    }
}
