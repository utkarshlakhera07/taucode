package app.aerocode.companion.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

object ObsidianColors {
    val Canvas = Color(0xFF0D0D0F)
    val Surface = Color(0xFF16161A)
    val SurfaceElevated = Color(0xFF1D1D22)
    val Border = Color(0x14FFFFFF)
    val TextPrimary = Color(0xFFF4F4F6)
    val TextMuted = Color(0xFF9CA3AF)
    val AccentBlue = Color(0xFF60A5FA)
    val AccentGreen = Color(0xFF34D399)
    val AccentAmber = Color(0xFFFBBF24)
    val AccentRed = Color(0xFFF87171)
}

private val ObsidianColorScheme = darkColorScheme(
    primary = ObsidianColors.AccentBlue,
    onPrimary = ObsidianColors.Canvas,
    secondary = ObsidianColors.AccentGreen,
    onSecondary = ObsidianColors.Canvas,
    background = ObsidianColors.Canvas,
    onBackground = ObsidianColors.TextPrimary,
    surface = ObsidianColors.Surface,
    onSurface = ObsidianColors.TextPrimary,
    surfaceVariant = ObsidianColors.SurfaceElevated,
    onSurfaceVariant = ObsidianColors.TextMuted,
    outline = Color(0x2EFFFFFF),
    error = ObsidianColors.AccentRed,
    onError = ObsidianColors.Canvas,
)

private val AeroCodeTypography = Typography(
    titleLarge = TextStyle(
        fontWeight = FontWeight.SemiBold,
        fontSize = 20.sp,
        lineHeight = 26.sp,
        color = ObsidianColors.TextPrimary,
    ),
    titleMedium = TextStyle(
        fontWeight = FontWeight.SemiBold,
        fontSize = 15.sp,
        lineHeight = 20.sp,
        color = ObsidianColors.TextPrimary,
    ),
    bodyMedium = TextStyle(
        fontWeight = FontWeight.Normal,
        fontSize = 14.sp,
        lineHeight = 20.sp,
        color = ObsidianColors.TextPrimary,
    ),
    bodySmall = TextStyle(
        fontWeight = FontWeight.Normal,
        fontSize = 12.sp,
        lineHeight = 16.sp,
        color = ObsidianColors.TextMuted,
    ),
    labelMedium = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontWeight = FontWeight.Medium,
        fontSize = 12.sp,
        lineHeight = 16.sp,
    ),
)

@Composable
fun AeroCodeTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = ObsidianColorScheme,
        typography = AeroCodeTypography,
        content = content,
    )
}
