package app.aerocode.companion.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.CleaningServices
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.InsertDriveFile
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Send
import androidx.compose.material.icons.rounded.StopCircle
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.aerocode.companion.theme.ObsidianColors
import app.aerocode.companion.ui.CompanionUiState

@Composable
fun RemoteControlScreen(
    state: CompanionUiState,
    onRefreshAll: () -> Unit,
    onTrimRam: () -> Unit,
    onStopBackend: () -> Unit,
    onOpenDirectory: (String) -> Unit,
    onNavigateUp: () -> Unit,
    onOpenFile: (String) -> Unit,
    onCloseFile: () -> Unit,
    onSelectTerminal: (Long) -> Unit,
    onRefreshTerminal: () -> Unit,
    onTerminalCommandChange: (String) -> Unit,
    onSendTerminalCommand: () -> Unit,
    onSendTerminalKey: (String) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Remote Desktop Control", style = MaterialTheme.typography.titleLarge)
            IconButton(onClick = onRefreshAll, enabled = !state.isLoadingControl) {
                Icon(Icons.Rounded.Refresh, contentDescription = "Refresh All")
            }
        }

        if (state.isLoadingControl) {
            LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
        }

        if (state.controlError != null) {
            Card(
                colors = CardDefaults.cardColors(containerColor = ObsidianColors.AccentRed.copy(alpha = 0.14f)),
                border = BorderStroke(1.dp, ObsidianColors.AccentRed.copy(alpha = 0.4f)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(
                    text = state.controlError,
                    color = ObsidianColors.AccentRed,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(12.dp),
                )
            }
        }

        if (state.controlNotice != null) {
            Card(
                colors = CardDefaults.cardColors(containerColor = ObsidianColors.AccentBlue.copy(alpha = 0.12f)),
                border = BorderStroke(1.dp, ObsidianColors.AccentBlue.copy(alpha = 0.35f)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(
                    text = state.controlNotice,
                    color = ObsidianColors.AccentBlue,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(12.dp),
                )
            }
        }

        // 1. Live RAM & Backend Stats Card
        Card(
            colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
            border = BorderStroke(1.dp, ObsidianColors.Border),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        imageVector = Icons.Rounded.Memory,
                        contentDescription = null,
                        tint = ObsidianColors.AccentBlue,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(Modifier.width(8.dp))
                    Text("RAM & Backend Telemetry", style = MaterialTheme.typography.titleMedium)
                }

                val stats = state.stats
                if (stats == null) {
                    Text(
                        text = "Tap Refresh after pairing to load live desktop telemetry.",
                        style = MaterialTheme.typography.bodySmall,
                    )
                } else {
                    Text(
                        text = "AeroCode App: ${formatBytes(stats.appRssBytes)} · System RAM Load: ${stats.systemMemoryLoadPct ?: 0}% (${formatBytes(stats.systemAvailableBytes)} free / ${formatBytes(stats.systemTotalBytes)})",
                        style = MaterialTheme.typography.bodySmall,
                    )
                    Text(
                        text = if (stats.backendRunning) {
                            "Antigravity Backend: Running (${formatBytes(stats.backendRssBytes)})"
                        } else {
                            "Antigravity Backend: Stopped (0 MB)"
                        },
                        color = if (stats.backendRunning) ObsidianColors.AccentGreen else ObsidianColors.TextMuted,
                        style = MaterialTheme.typography.bodySmall,
                    )
                    Text(
                        text = "Shared Browser: ${if (stats.browserOpen) "Open" else "Closed"} · Local Brain: ${stats.localUsage.conversations} convs (${stats.localUsage.files} files)",
                        style = MaterialTheme.typography.bodySmall,
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    OutlinedButton(
                        onClick = onTrimRam,
                        modifier = Modifier.weight(1f),
                    ) {
                        Icon(Icons.Rounded.CleaningServices, contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Trim RAM")
                    }
                    OutlinedButton(
                        onClick = onStopBackend,
                        enabled = state.stats?.backendRunning == true,
                        modifier = Modifier.weight(1f),
                    ) {
                        Icon(Icons.Rounded.StopCircle, contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text("Stop Backend")
                    }
                }
            }
        }

        // 2. Open File Viewer (when a file is selected)
        if (state.openFile != null) {
            Card(
                colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
                border = BorderStroke(1.dp, ObsidianColors.AccentBlue.copy(alpha = 0.45f)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = state.openFile.path,
                            style = MaterialTheme.typography.labelMedium,
                            color = ObsidianColors.AccentBlue,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        IconButton(onClick = onCloseFile, modifier = Modifier.size(28.dp)) {
                            Icon(Icons.Rounded.Close, contentDescription = "Close file", modifier = Modifier.size(18.dp))
                        }
                    }
                    Surface(
                        color = ObsidianColors.Canvas,
                        shape = MaterialTheme.shapes.small,
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(max = 280.dp),
                    ) {
                        Text(
                            text = state.openFile.content,
                            fontFamily = FontFamily.Monospace,
                            fontSize = 11.sp,
                            lineHeight = 16.sp,
                            color = ObsidianColors.TextPrimary,
                            modifier = Modifier
                                .verticalScroll(rememberScrollState())
                                .horizontalScroll(rememberScrollState())
                                .padding(10.dp),
                        )
                    }
                }
            }
        }

        // 3. Workspace File Browser
        Card(
            colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
            border = BorderStroke(1.dp, ObsidianColors.Border),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text("Workspace Files", style = MaterialTheme.typography.titleMedium)
                    if (state.pathHistory.isNotEmpty()) {
                        IconButton(onClick = onNavigateUp, modifier = Modifier.size(28.dp)) {
                            Icon(Icons.Rounded.ArrowUpward, contentDescription = "Parent folder", modifier = Modifier.size(18.dp))
                        }
                    }
                }
                if (state.workspaceRoot.isNotBlank()) {
                    Text(
                        text = state.workspaceRoot,
                        style = MaterialTheme.typography.labelMedium,
                        color = ObsidianColors.TextMuted,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                if (state.workspaceEntries.isEmpty()) {
                    Text("No workspace entries loaded.", style = MaterialTheme.typography.bodySmall)
                } else {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(max = 220.dp)
                            .verticalScroll(rememberScrollState()),
                    ) {
                        state.workspaceEntries.take(80).forEachIndexed { idx, entry ->
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable {
                                        if (entry.isDir) onOpenDirectory(entry.path) else onOpenFile(entry.path)
                                    }
                                    .padding(vertical = 7.dp, horizontal = 4.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Icon(
                                    imageVector = if (entry.isDir) Icons.Rounded.Folder else Icons.Rounded.InsertDriveFile,
                                    contentDescription = null,
                                    tint = if (entry.isDir) ObsidianColors.AccentAmber else ObsidianColors.TextMuted,
                                    modifier = Modifier.size(16.dp),
                                )
                                Text(
                                    text = entry.name,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = ObsidianColors.TextPrimary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f),
                                )
                                if (!entry.isDir) {
                                    Text(
                                        text = formatBytes(entry.size),
                                        style = MaterialTheme.typography.labelMedium,
                                        color = ObsidianColors.TextMuted,
                                    )
                                }
                            }
                            if (idx < state.workspaceEntries.size - 1) {
                                HorizontalDivider(color = ObsidianColors.Border)
                            }
                        }
                    }
                }
            }
        }

        // 4. Remote Terminal Output & Command Input
        Card(
            colors = CardDefaults.cardColors(containerColor = ObsidianColors.Surface),
            border = BorderStroke(1.dp, ObsidianColors.Border),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(
                            imageVector = Icons.Rounded.Terminal,
                            contentDescription = null,
                            tint = ObsidianColors.AccentGreen,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(Modifier.width(8.dp))
                        Text("Remote Terminal", style = MaterialTheme.typography.titleMedium)
                    }
                    IconButton(onClick = onRefreshTerminal, modifier = Modifier.size(28.dp)) {
                        Icon(Icons.Rounded.Refresh, contentDescription = "Refresh terminal", modifier = Modifier.size(18.dp))
                    }
                }

                if (state.terminals.isNotEmpty()) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        state.terminals.forEach { term ->
                            FilterChip(
                                selected = term.id == state.selectedTerminalId,
                                onClick = { onSelectTerminal(term.id) },
                                label = { Text(term.title.ifBlank { "Terminal ${term.id}" }) },
                            )
                        }
                    }
                }

                Surface(
                    color = ObsidianColors.Canvas,
                    shape = MaterialTheme.shapes.small,
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 110.dp, max = 220.dp),
                ) {
                    Text(
                        text = state.terminalOutput.ifBlank { "(No terminal output yet)" },
                        fontFamily = FontFamily.Monospace,
                        fontSize = 11.sp,
                        lineHeight = 15.sp,
                        color = ObsidianColors.TextPrimary,
                        modifier = Modifier
                            .verticalScroll(rememberScrollState())
                            .padding(10.dp),
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    OutlinedTextField(
                        value = state.terminalCommandInput,
                        onValueChange = onTerminalCommandChange,
                        placeholder = { Text("Enter command...") },
                        singleLine = true,
                        modifier = Modifier.weight(1f),
                    )
                    Button(
                        onClick = onSendTerminalCommand,
                        enabled = state.terminalCommandInput.isNotBlank(),
                    ) {
                        Icon(Icons.Rounded.Send, contentDescription = "Run", modifier = Modifier.size(16.dp))
                    }
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    listOf(
                        "enter" to "Enter",
                        "ctrl+c" to "Ctrl+C",
                        "ctrl+d" to "Ctrl+D",
                        "tab" to "Tab",
                        "escape" to "Esc",
                    ).forEach { (key, label) ->
                        AssistChip(
                            onClick = { onSendTerminalKey(key) },
                            label = { Text(label, style = MaterialTheme.typography.labelMedium) },
                        )
                    }
                }
            }
        }
    }
}

private fun formatBytes(bytes: Long?): String {
    if (bytes == null || bytes < 0) return "—"
    val mb = bytes / (1024.0 * 1024.0)
    return if (mb >= 1024.0) {
        String.format("%.1f GB", mb / 1024.0)
    } else {
        String.format("%.0f MB", mb)
    }
}
