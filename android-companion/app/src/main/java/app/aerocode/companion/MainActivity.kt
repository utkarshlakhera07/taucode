package app.aerocode.companion

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Chat
import androidx.compose.material.icons.rounded.Link
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import app.aerocode.companion.theme.AeroCodeTheme
import app.aerocode.companion.theme.ObsidianColors
import app.aerocode.companion.ui.CompanionTab
import app.aerocode.companion.ui.CompanionViewModel
import app.aerocode.companion.ui.screens.ByokChatScreen
import app.aerocode.companion.ui.screens.ConnectScreen
import app.aerocode.companion.ui.screens.RemoteControlScreen

class MainActivity : ComponentActivity() {
    private val viewModel: CompanionViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        handlePairingIntent(intent)
        setContent {
            AeroCodeTheme {
                CompanionApp(viewModel = viewModel)
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handlePairingIntent(intent)
    }

    private fun handlePairingIntent(intent: Intent?) {
        val data = intent?.data ?: return
        if (data.scheme.equals("aerocode", ignoreCase = true) &&
            data.host.equals("pair", ignoreCase = true)
        ) {
            viewModel.handleIncomingPairingUri(data.toString(), autoConnect = true)
        }
    }
}

@Composable
private fun CompanionApp(viewModel: CompanionViewModel) {
    val state by viewModel.uiState.collectAsState()

    Scaffold(
        containerColor = ObsidianColors.Canvas,
        bottomBar = {
            NavigationBar(containerColor = ObsidianColors.Surface) {
                NavigationBarItem(
                    selected = state.activeTab == CompanionTab.CONNECT,
                    onClick = { viewModel.selectTab(CompanionTab.CONNECT) },
                    icon = { Icon(Icons.Rounded.Link, contentDescription = null) },
                    label = { Text(CompanionTab.CONNECT.label) },
                )
                NavigationBarItem(
                    selected = state.activeTab == CompanionTab.CONTROL,
                    onClick = { viewModel.selectTab(CompanionTab.CONTROL) },
                    icon = { Icon(Icons.Rounded.Terminal, contentDescription = null) },
                    label = { Text(CompanionTab.CONTROL.label) },
                )
                NavigationBarItem(
                    selected = state.activeTab == CompanionTab.CHAT,
                    onClick = { viewModel.selectTab(CompanionTab.CHAT) },
                    icon = { Icon(Icons.Rounded.Chat, contentDescription = null) },
                    label = { Text(CompanionTab.CHAT.label) },
                )
            }
        },
    ) { innerPadding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
        ) {
            when (state.activeTab) {
                CompanionTab.CONNECT -> ConnectScreen(
                    state = state,
                    onPairingUriChange = viewModel::updatePairingUri,
                    onParsePairingUri = { uri -> viewModel.handleIncomingPairingUri(uri, autoConnect = true) },
                    onHostUrlChange = viewModel::updateHostUrl,
                    onTokenChange = viewModel::updateToken,
                    onTestAndSave = { viewModel.testAndSaveConnection(persist = true) },
                    onClearSaved = viewModel::clearSavedConnection,
                )

                CompanionTab.CONTROL -> RemoteControlScreen(
                    state = state,
                    onRefreshAll = viewModel::refreshAllRemoteControl,
                    onTrimRam = viewModel::trimDesktopRam,
                    onStopBackend = viewModel::stopDesktopBackend,
                    onOpenDirectory = viewModel::openWorkspaceDirectory,
                    onNavigateUp = viewModel::navigateWorkspaceUp,
                    onOpenFile = viewModel::openWorkspaceFile,
                    onCloseFile = viewModel::closeOpenFile,
                    onSelectTerminal = viewModel::selectTerminal,
                    onRefreshTerminal = viewModel::refreshTerminalOutput,
                    onTerminalCommandChange = viewModel::updateTerminalCommandInput,
                    onSendTerminalCommand = viewModel::sendTerminalCommand,
                    onSendTerminalKey = viewModel::sendTerminalKey,
                )

                CompanionTab.CHAT -> ByokChatScreen(
                    state = state,
                    onSelectMode = viewModel::setChatMode,
                    onSelectProvider = viewModel::selectByokProvider,
                    onEndpointChange = viewModel::updateByokEndpoint,
                    onModelChange = viewModel::updateByokModel,
                    onApiKeyChange = viewModel::updateByokApiKey,
                    onDesktopProfileIdChange = viewModel::updateDesktopProfileId,
                    onSystemPromptChange = viewModel::updateSystemPrompt,
                    onSaveByokSettings = viewModel::saveByokSettings,
                    onClearByokKey = viewModel::clearByokKey,
                    onPromptChange = viewModel::updateChatPrompt,
                    onSendChat = viewModel::sendChatMessage,
                    onClearHistory = viewModel::clearChatHistory,
                )
            }
        }
    }
}
