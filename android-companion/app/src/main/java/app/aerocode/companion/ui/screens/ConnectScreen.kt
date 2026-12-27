package app.aerocode.companion.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Key
import androidx.compose.material.icons.rounded.Link
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import app.aerocode.companion.security.EncryptedCredentialStore
import app.aerocode.companion.theme.ObsidianColors
import app.aerocode.companion.ui.CompanionUiState

@Composable
fun ConnectScreen(
    state: CompanionUiState,
    onPairingUriChange: (String) -> Unit,
    onParsePairingUri: (String) -> Unit,
    onHostUrlChange: (String) -> Unit,
    onTokenChange: (String) -> Unit,
    onTestAndSave: () -> Unit,
    onClearSaved: () -> Unit,
) {
    val clipboard = LocalClipboardManager.current
    var showToken by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Text(
            text = "AeroCode Remote Companion",
            style = MaterialTheme.typography.titleLarge,
        )
        Text(
            text = "Pair with a Desktop AeroCode instance on your local network or use standalone BYOK chat.",
            style = MaterialTheme.typography.bodySmall,
        )

        // Connection Status Card
        Card(
            colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
            border = BorderStroke(1.dp, ObsidianColors.Border),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                val isConnected = state.connectedPing?.ok == true
                Icon(
                    imageVector = if (isConnected) Icons.Rounded.CheckCircle else Icons.Rounded.ErrorOutline,
                    contentDescription = null,
                    tint = if (isConnected) ObsidianColors.AccentGreen else ObsidianColors.TextMuted,
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = if (isConnected) {
                            "Connected · ${state.connectedPing?.app} v${state.connectedPing?.version}"
                        } else {
                            "Not Connected"
                        },
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "Keystore Token: ${EncryptedCredentialStore.maskSecret(state.tokenInput)}",
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }

        if (state.connectError != null) {
            Card(
                colors = CardDefaults.cardColors(containerColor = ObsidianColors.AccentRed.copy(alpha = 0.14f)),
                border = BorderStroke(1.dp, ObsidianColors.AccentRed.copy(alpha = 0.4f)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(
                    text = state.connectError,
                    color = ObsidianColors.AccentRed,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(12.dp),
                )
            }
        }

        if (state.connectMessage != null) {
            Card(
                colors = CardDefaults.cardColors(containerColor = ObsidianColors.AccentGreen.copy(alpha = 0.12f)),
                border = BorderStroke(1.dp, ObsidianColors.AccentGreen.copy(alpha = 0.35f)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(
                    text = state.connectMessage,
                    color = ObsidianColors.AccentGreen,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(12.dp),
                )
            }
        }

        // Quick Pair URI Card
        Card(
            colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
            border = BorderStroke(1.dp, ObsidianColors.Border),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        imageVector = Icons.Rounded.Link,
                        contentDescription = null,
                        tint = ObsidianColors.AccentBlue,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(Modifier.width(8.dp))
                    Text("Pair via URI or QR Link", style = MaterialTheme.typography.titleMedium)
                }
                Text(
                    text = "Paste aerocode://pair?host=...&port=...&token=... from Settings → Companion on Desktop.",
                    style = MaterialTheme.typography.bodySmall,
                )
                OutlinedTextField(
                    value = state.pairingUriInput,
                    onValueChange = onPairingUriChange,
                    label = { Text("Pairing URI") },
                    placeholder = { Text("aerocode://pair?host=192.168.1.20&port=8787&token=...") },
                    singleLine = true,
                    trailingIcon = {
                        IconButton(onClick = {
                            clipboard.getText()?.text?.let { pasted ->
                                onPairingUriChange(pasted)
                            }
                        }) {
                            Icon(Icons.Rounded.ContentPaste, contentDescription = "Paste URI")
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    onClick = { onParsePairingUri(state.pairingUriInput) },
                    enabled = state.pairingUriInput.isNotBlank() && !state.isPinging,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("Parse URI & Connect")
                }
            }
        }

        // Manual Host & Keystore Token Card
        Card(
            colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
            border = BorderStroke(1.dp, ObsidianColors.Border),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        imageVector = Icons.Rounded.Key,
                        contentDescription = null,
                        tint = ObsidianColors.AccentBlue,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(Modifier.width(8.dp))
                    Text("Manual Host & Bearer Token", style = MaterialTheme.typography.titleMedium)
                }

                OutlinedTextField(
                    value = state.hostUrlInput,
                    onValueChange = onHostUrlChange,
                    label = { Text("Desktop Host URL") },
                    placeholder = { Text("http://192.168.1.20:8787") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )

                OutlinedTextField(
                    value = state.tokenInput,
                    onValueChange = onTokenChange,
                    label = { Text("Bearer Token") },
                    singleLine = true,
                    visualTransformation = if (showToken) VisualTransformation.None else PasswordVisualTransformation(),
                    trailingIcon = {
                        IconButton(onClick = { showToken = !showToken }) {
                            Icon(
                                imageVector = if (showToken) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility,
                                contentDescription = "Toggle token visibility",
                            )
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                )

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Button(
                        onClick = onTestAndSave,
                        enabled = !state.isPinging,
                        modifier = Modifier.weight(1f),
                    ) {
                        if (state.isPinging) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(16.dp),
                                strokeWidth = 2.dp,
                                color = ObsidianColors.Canvas,
                            )
                            Spacer(Modifier.width(8.dp))
                        }
                        Text("Ping & Save")
                    }

                    OutlinedButton(
                        onClick = onClearSaved,
                        enabled = !state.isPinging && (state.hasSavedToken || state.hostUrlInput.isNotBlank()),
                    ) {
                        Icon(Icons.Rounded.Delete, contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Clear")
                    }
                }
            }
        }

        Spacer(Modifier.height(12.dp))
    }
}
