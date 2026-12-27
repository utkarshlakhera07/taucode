package app.aerocode.companion.security

import android.content.Context
import android.content.SharedPreferences
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey
import app.aerocode.companion.model.ByokProvider

data class StoredCompanionConfig(
    val baseUrl: String = "",
    val token: String = "",
)

data class StoredByokConfig(
    val provider: ByokProvider = ByokProvider.ANTHROPIC,
    val endpoint: String = ByokProvider.ANTHROPIC.defaultEndpoint,
    val model: String = ByokProvider.ANTHROPIC.defaultModel,
    val apiKey: String = "",
    val desktopProfileId: String = "",
)

interface CredentialStore {
    fun loadCompanionConfig(): StoredCompanionConfig
    fun saveCompanionConfig(baseUrl: String, token: String)
    fun clearCompanionConfig()

    fun loadByokConfig(): StoredByokConfig
    fun saveByokConfig(config: StoredByokConfig)
    fun clearByokApiKey()
}

/**
 * Stores Companion Bearer tokens and Mobile BYOK API keys exclusively in
 * Android Keystore-backed EncryptedSharedPreferences (AES256-SIV keys, AES256-GCM values).
 * Secrets are never written to plaintext SharedPreferences or logs.
 */
class EncryptedCredentialStore(context: Context) : CredentialStore {
    private val appContext = context.applicationContext

    private val prefs: SharedPreferences by lazy {
        val masterKey = MasterKey.Builder(appContext)
            .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
            .build()

        EncryptedSharedPreferences.create(
            appContext,
            PREFS_FILE_NAME,
            masterKey,
            EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
            EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
        )
    }

    override fun loadCompanionConfig(): StoredCompanionConfig {
        return StoredCompanionConfig(
            baseUrl = prefs.getString(KEY_COMPANION_URL, "").orEmpty(),
            token = prefs.getString(KEY_COMPANION_TOKEN, "").orEmpty(),
        )
    }

    override fun saveCompanionConfig(baseUrl: String, token: String) {
        prefs.edit()
            .putString(KEY_COMPANION_URL, baseUrl.trim())
            .putString(KEY_COMPANION_TOKEN, token.trim())
            .apply()
    }

    override fun clearCompanionConfig() {
        prefs.edit()
            .remove(KEY_COMPANION_URL)
            .remove(KEY_COMPANION_TOKEN)
            .apply()
    }

    override fun loadByokConfig(): StoredByokConfig {
        val provider = ByokProvider.fromId(prefs.getString(KEY_BYOK_PROVIDER, ByokProvider.ANTHROPIC.id))
        val endpoint = prefs.getString(KEY_BYOK_ENDPOINT, "").orEmpty().ifBlank { provider.defaultEndpoint }
        val model = prefs.getString(KEY_BYOK_MODEL, "").orEmpty().ifBlank { provider.defaultModel }
        val apiKey = prefs.getString(KEY_BYOK_API_KEY, "").orEmpty()
        val desktopProfileId = prefs.getString(KEY_BYOK_DESKTOP_PROFILE, "").orEmpty()
        return StoredByokConfig(
            provider = provider,
            endpoint = endpoint,
            model = model,
            apiKey = apiKey,
            desktopProfileId = desktopProfileId,
        )
    }

    override fun saveByokConfig(config: StoredByokConfig) {
        prefs.edit()
            .putString(KEY_BYOK_PROVIDER, config.provider.id)
            .putString(KEY_BYOK_ENDPOINT, config.endpoint.trim())
            .putString(KEY_BYOK_MODEL, config.model.trim())
            .putString(KEY_BYOK_API_KEY, config.apiKey.trim())
            .putString(KEY_BYOK_DESKTOP_PROFILE, config.desktopProfileId.trim())
            .apply()
    }

    override fun clearByokApiKey() {
        prefs.edit()
            .remove(KEY_BYOK_API_KEY)
            .apply()
    }

    companion object {
        private const val PREFS_FILE_NAME = "aerocode_companion_secure_vault"
        private const val KEY_COMPANION_URL = "companion_base_url"
        private const val KEY_COMPANION_TOKEN = "companion_bearer_token"
        private const val KEY_BYOK_PROVIDER = "byok_provider"
        private const val KEY_BYOK_ENDPOINT = "byok_endpoint"
        private const val KEY_BYOK_MODEL = "byok_model"
        private const val KEY_BYOK_API_KEY = "byok_api_key"
        private const val KEY_BYOK_DESKTOP_PROFILE = "byok_desktop_profile_id"

        fun maskSecret(secret: String): String {
            val trimmed = secret.trim()
            if (trimmed.isEmpty()) return "Not set"
            if (trimmed.length <= 8) return "••••••••"
            return "${trimmed.take(4)}••••${trimmed.takeLast(4)}"
        }
    }
}
