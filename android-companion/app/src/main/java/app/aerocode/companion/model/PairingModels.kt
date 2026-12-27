package app.aerocode.companion.model

import java.net.URI
import java.net.URLDecoder
import java.nio.charset.StandardCharsets

data class PairingConfig(
    val baseUrl: String,
    val token: String,
)

object PairingParser {
    private const val DEFAULT_PORT = 8787

    fun parsePairingUri(rawUri: String): Result<PairingConfig> {
        val trimmed = rawUri.trim()
        if (trimmed.isEmpty()) {
            return Result.failure(IllegalArgumentException("Pairing URI cannot be empty"))
        }

        val uri = runCatching { URI(trimmed) }.getOrElse {
            return Result.failure(IllegalArgumentException("Malformed pairing URI"))
        }

        if (!uri.scheme.equals("aerocode", ignoreCase = true)) {
            return Result.failure(IllegalArgumentException("Unsupported pairing scheme: ${uri.scheme ?: "none"}"))
        }

        if (!uri.host.equals("pair", ignoreCase = true)) {
            return Result.failure(IllegalArgumentException("Invalid pairing host: expected 'pair'"))
        }

        val params = parseQueryParams(uri.rawQuery.orEmpty())
        val host = params["host"]?.trim().orEmpty()
        if (host.isEmpty() || host.contains('@') || host.any { it.isWhitespace() }) {
            return Result.failure(IllegalArgumentException("Missing or invalid 'host' parameter"))
        }

        val portRaw = params["port"]?.trim()
        val port = if (portRaw.isNullOrEmpty()) {
            DEFAULT_PORT
        } else {
            val parsed = portRaw.toIntOrNull()
                ?: return Result.failure(IllegalArgumentException("Port must be numeric"))
            if (parsed !in 1..65535) {
                return Result.failure(IllegalArgumentException("Port out of valid range (1..65535): $parsed"))
            }
            parsed
        }

        val token = params["token"]?.trim().orEmpty()
        if (token.isEmpty()) {
            return Result.failure(IllegalArgumentException("Missing 'token' parameter"))
        }

        val httpScheme = params["scheme"]?.trim()?.lowercase()?.takeIf { it == "http" || it == "https" } ?: "http"
        val formattedHost = if (host.contains(':') && !host.startsWith("[")) "[$host]" else host
        val candidateUrl = "$httpScheme://$formattedHost:$port"

        val validatedUrl = validateHttpBaseUrl(candidateUrl).getOrElse { err ->
            return Result.failure(err)
        }

        return Result.success(PairingConfig(baseUrl = validatedUrl, token = token))
    }

    fun validateHttpBaseUrl(rawUrl: String): Result<String> {
        val trimmed = rawUrl.trim().trimEnd('/')
        if (trimmed.isEmpty()) {
            return Result.failure(IllegalArgumentException("Host URL cannot be empty"))
        }

        val uri = runCatching { URI(trimmed) }.getOrElse {
            return Result.failure(IllegalArgumentException("Invalid URL syntax"))
        }

        val scheme = uri.scheme?.lowercase()
        if (scheme != "http" && scheme != "https") {
            return Result.failure(IllegalArgumentException("URL scheme must be http:// or https://"))
        }

        if (uri.rawUserInfo != null) {
            return Result.failure(IllegalArgumentException("URL must not embed user credentials"))
        }

        val host = uri.host
        if (host.isNullOrBlank()) {
            return Result.failure(IllegalArgumentException("URL must contain a valid hostname or IP"))
        }

        if (uri.port != -1 && uri.port !in 1..65535) {
            return Result.failure(IllegalArgumentException("Port out of valid range (1..65535)"))
        }

        val portSuffix = if (uri.port != -1) ":${uri.port}" else ""
        val pathSuffix = uri.rawPath?.takeIf { it.isNotEmpty() && it != "/" }?.trimEnd('/') ?: ""
        return Result.success("$scheme://$host$portSuffix$pathSuffix")
    }

    private fun parseQueryParams(rawQuery: String): Map<String, String> {
        if (rawQuery.isEmpty()) return emptyMap()
        val result = LinkedHashMap<String, String>()
        for (pair in rawQuery.split('&')) {
            if (pair.isEmpty()) continue
            val eqIdx = pair.indexOf('=')
            val rawKey = if (eqIdx >= 0) pair.substring(0, eqIdx) else pair
            val rawVal = if (eqIdx >= 0) pair.substring(eqIdx + 1) else ""
            val key = URLDecoder.decode(rawKey, StandardCharsets.UTF_8.name())
            val value = URLDecoder.decode(rawVal, StandardCharsets.UTF_8.name())
            result[key] = value
        }
        return result
    }
}
