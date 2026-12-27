package app.aerocode.companion.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.ExpandLess
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.Send
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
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
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import app.aerocode.companion.model.ByokProvider
import app.aerocode.companion.model.ChatMode
import app.aerocode.companion.security.EncryptedCredentialStore
import app.aerocode.companion.theme.ObsidianColors
import app.aerocode.companion.ui.CompanionUiState

@Composable
fun ByokChatScreen(
    state: CompanionUiState,
    onSelectMode: (ChatMode) -> Unit,
    onSelectProvider: (ByokProvider) -> Unit,
    onEndpointChange: (String) -> Unit,
    onModelChange: (String) -> Unit,
    onApiKeyChange: (String) -> Unit,
    onDesktopProfileIdChange: (String) -> Unit,
    onSystemPromptChange: (String) -> Unit,
    onSaveByokSettings: () -> Unit,
    onClearByokKey: () -> Unit,
    onPromptChange: (String) -> Unit,
    onSendChat: () -> Unit,
    onClearHistory: () -> Unit,
) {
    var configExpanded by remember { mutableStateOf(false) }
    var showApiKey by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Custom API (BYOK) Chat", style = MaterialTheme.typography.titleLarge)
            Row {
                IconButton(onClick = { configExpanded = !configExpanded }) {
                    Icon(
                        imageVector = if (configExpanded) Icons.Rounded.ExpandLess else Icons.Rounded.Settings,
                        contentDescription = "BYOK Settings",
                    )
                }
                IconButton(onClick = onClearHistory, enabled = state.messages.isNotEmpty()) {
                    Icon(Icons.Rounded.Delete, contentDescription = "Clear messages")
                }
            }
        }

        // Mode switcher: Desktop Relay vs Direct Mobile BYOK
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            FilterChip(
                selected = state.chatMode == ChatMode.DESKTOP_RELAY,
                onClick = { onSelectMode(ChatMode.DESKTOP_RELAY) },
                label = { Text("Desktop Relay") },
            )
            FilterChip(
                selected = state.chatMode == ChatMode.DIRECT_MOBILE_BYOK,
                onClick = { onSelectMode(ChatMode.DIRECT_MOBILE_BYOK) },
                label = { Text("Direct Mobile BYOK") },
            )
        }

        if (configExpanded) {
            Card(
                colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
                border = BorderStroke(1.dp, ObsidianColors.Border),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(
                    modifier = Modifier.padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (state.chatMode == ChatMode.DIRECT_MOBILE_BYOK) {
                        Text(
                            text = "Direct Mobile BYOK (Keystore Encrypted)",
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            ByokProvider.entries.forEach { provider ->
                                FilterChip(
                                    selected = state.byokProvider == provider,
                                    onClick = { onSelectProvider(provider) },
                                    label = { Text(provider.displayName) },
                                )
                            }
                        }
                        OutlinedTextField(
                            value = state.byokEndpoint,
                            onValueChange = onEndpointChange,
                            label = { Text("Endpoint URL") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        OutlinedTextField(
                            value = state.byokModel,
                            onValueChange = onModelChange,
                            label = { Text("Model") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        OutlinedTextField(
                            value = state.byokApiKeyInput,
                            onValueChange = onApiKeyChange,
                            label = { Text("API Key (${EncryptedCredentialStore.maskSecret(state.byokApiKeyInput)})") },
                            singleLine = true,
                            visualTransformation = if (showApiKey) VisualTransformation.None else PasswordVisualTransformation(),
                            trailingIcon = {
                                IconButton(onClick = { showApiKey = !showApiKey }) {
                                    Icon(
                                        imageVector = if (showApiKey) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility,
                                        contentDescription = "Toggle key visibility",
                                    )
                                }
                            },
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Button(
                                onClick = onSaveByokSettings,
                                modifier = Modifier.weight(1f),
                            ) {
                                Text("Save in Keystore")
                            }
                            OutlinedButton(onClick = onClearByokKey) {
                                Text("Clear Key")
                            }
                        }
                    } else {
                        Text(
                            text = "Desktop Relay Options",
                            style = MaterialTheme.typography.titleMedium,
                        )
                        OutlinedTextField(
                            value = state.desktopProfileIdInput,
                            onValueChange = onDesktopProfileIdChange,
                            label = { Text("Desktop BYOK Profile ID (optional)") },
                            placeholder = { Text("Blank = active profile on desktop") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }

                    OutlinedTextField(
                        value = state.systemPromptInput,
                        onValueChange = onSystemPromptChange,
                        label = { Text("System Prompt (optional)") },
                        maxLines = 2,
                        modifier = Modifier.fillMaxWidth(),
                    )

                    if (state.byokNotice != null) {
                        Text(
                            text = state.byokNotice,
                            style = MaterialTheme.typography.bodySmall,
                            color = ObsidianColors.AccentBlue,
                        )
                    }
                }
            }
        }

        // Messages list
        LazyColumn(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (state.messages.isEmpty()) {
                item {
                    Card(
                        colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
                        border = BorderStroke(1.dp, ObsidianColors.Border),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Column(
                            modifier = Modifier.padding(14.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Text(
                                text = if (state.chatMode == ChatMode.DESKTOP_RELAY) {
                                    "Desktop Relay Mode"
                                } else {
                                    "Direct Mobile BYOK (${state.byokProvider.displayName})"
                                },
                                style = MaterialTheme.typography.titleMedium,
                            )
                            Text(
                                text = if (state.chatMode == ChatMode.DESKTOP_RELAY) {
                                    "Messages route through your paired Desktop AeroCode instance (/api/v1/chat) using your OS Keychain BYOK keys."
                                } else {
                                    "Messages go directly from your phone to ${state.byokProvider.displayName} using your local Keystore-encrypted API key."
                                },
                                style = MaterialTheme.typography.bodySmall,
                            )
                        }
                    }
                }
            } else {
                items(state.messages, key = { it.id }) { msg ->
                    val isUser = msg.role == "user"
                    val isError = msg.role == "error"
                    val bgColor = when {
                        isUser -> ObsidianColors.SurfaceElevated
                        isError -> ObsidianColors.AccentRed.copy(alpha = 0.14f)
                        else -> ObsidianColors.Surface
                    }
                    val borderColor = when {
                        isError -> ObsidianColors.AccentRed.copy(alpha = 0.4f)
                        isUser -> ObsidianColors.AccentBlue.copy(alpha = 0.35f)
                        else -> ObsidianColors.Border
                    }
                    Card(
                        colors = CardDefaults.cardColors(containerColor = bgColor),
                        border = BorderStroke(1.dp, borderColor),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Column(
                            modifier = Modifier.padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Text(
                                text = when {
                                    isUser -> "You"
                                    msg.sourceLabel.isNotBlank() -> msg.sourceLabel
                                    else -> "Assistant"
                                },
                                style = MaterialTheme.typography.labelMedium,
                                color = when {
                                    isUser -> ObsidianColors.AccentBlue
                                    isError -> ObsidianColors.AccentRed
                                    else -> ObsidianColors.AccentGreen
                                },
                            )
                            Text(
                                text = msg.content,
                                style = MaterialTheme.typography.bodyMedium,
                                color = if (isError) ObsidianColors.AccentRed else ObsidianColors.TextPrimary,
                            )
                        }
                    }
                }
            }
        }

        // Composer
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedTextField(
                value = state.chatPromptInput,
                onValueChange = onPromptChange,
                placeholder = { Text("Ask AeroCode / BYOK model...") },
                maxLines = 3,
                modifier = Modifier.weight(1f),
            )
            Button(
                onClick = onSendChat,
                enabled = state.chatPromptInput.isNotBlank() && !state.isSendingChat,
            ) {
                if (state.isSendingChat) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(16.dp),
                        strokeWidth = 2.dp,
                        color = ObsidianColors.Canvas,
                    )
                } else {
                    Icon(Icons.Rounded.Send, contentDescription = "Send", modifier = Modifier.size(18.dp))
                }
            }
        }
    }
}
