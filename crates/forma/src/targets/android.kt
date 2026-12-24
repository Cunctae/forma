
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicSecureTextField
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldDecorator
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderState
import androidx.compose.material3.Text
import androidx.compose.material3.VerticalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.DeviceFontFamilyName
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.max
import androidx.compose.ui.unit.sp
import kotlin.time.Duration

class FormaShadow(val color: Color, val x: Dp, val y: Dp, val blur: Dp, val spread: Dp)

internal enum class FormaState { Hovered, Pressed, Focused, Disabled, Checked }

internal class FormaStyle {
    var background: Color? = null
    var foreground: Color? = null
    var borderColor: Color? = null
    var accent: Color? = null
    var borderWidth: Dp? = null
    var radius: Dp? = null
    var paddingX: Dp? = null
    var paddingY: Dp? = null
    var gap: Dp? = null
    var width: Dp? = null
    var height: Dp? = null
    var fontSize: Dp? = null
    var fontWeight: FontWeight? = null
    var fontFamily: List<String>? = null
    var shadow: FormaShadow? = null
    var transition: Duration? = null
    var heading: Int? = null

    val shape: Shape get() = RoundedCornerShape(radius ?: 0.dp)
    val padding get() = PaddingValues(paddingX ?: 0.dp, paddingY ?: 0.dp)

    /** Sizes are in sp, so they grow with the user's text size setting. */
    fun text(inherited: TextStyle) = inherited.merge(
        color = foreground ?: Color.Unspecified,
        fontSize = fontSize?.value?.sp ?: TextUnit.Unspecified,
        fontWeight = fontWeight,
        fontFamily = fontFamily?.let { names -> FontFamily(names.map { Font(DeviceFontFamilyName(it)) }) },
    )
}

@Composable
private fun states(source: InteractionSource, enabled: Boolean, checked: Boolean = false): Set<FormaState> {
    val hovered by source.collectIsHoveredAsState()
    val pressed by source.collectIsPressedAsState()
    val focused by source.collectIsFocusedAsState()
    return buildSet {
        if (!enabled) add(FormaState.Disabled)
        if (enabled && hovered) add(FormaState.Hovered)
        if (enabled && pressed) add(FormaState.Pressed)
        if (focused) add(FormaState.Focused)
        if (checked) add(FormaState.Checked)
    }
}

/** Moves to a new color over the duration of the style, or at once without one. */
@Composable
private fun animated(color: Color?, style: FormaStyle): Color {
    val time = style.transition?.inWholeMilliseconds?.toInt() ?: 0
    return animateColorAsState(color ?: Color.Transparent, tween(time), label = "color").value
}

private fun Modifier.formaShadow(style: FormaStyle): Modifier {
    val shadow = style.shadow ?: return this
    return dropShadow(style.shape, Shadow(shadow.blur, shadow.color, shadow.spread, DpOffset(shadow.x, shadow.y)))
}

private fun Modifier.formaBox(style: FormaStyle, background: Color?, border: Color?): Modifier =
    formaShadow(style)
        .background(background ?: Color.Transparent, style.shape)
        .border(style.borderWidth ?: 0.dp, if (style.borderWidth == null) Color.Transparent else border ?: Color.Transparent, style.shape)

@Composable
private fun FormaContent(style: FormaStyle, content: @Composable () -> Unit) {
    CompositionLocalProvider(
        LocalContentColor provides (style.foreground ?: LocalContentColor.current),
        LocalTextStyle provides style.text(LocalTextStyle.current),
        content = content,
    )
}

@Composable
internal fun FormaButton(
    onClick: () -> Unit, modifier: Modifier, enabled: Boolean, styles: (Set<FormaState>) -> FormaStyle,
    content: @Composable RowScope.() -> Unit,
) {
    val source = remember { MutableInteractionSource() }
    val style = styles(states(source, enabled))
    val background = animated(style.background, style)
    val foreground = style.foreground ?: LocalContentColor.current
    Button(
        onClick = onClick,
        // Replaces Material's own minimum size. The touch target stays at 48 dp.
        modifier = modifier.formaShadow(style).defaultMinSize(minWidth = 1.dp, minHeight = 1.dp),
        enabled = enabled,
        shape = style.shape,
        colors = ButtonDefaults.buttonColors(background, foreground, background, foreground),
        elevation = null,
        border = style.borderWidth?.let { BorderStroke(it, animated(style.borderColor, style)) },
        contentPadding = style.padding,
        interactionSource = source,
    ) {
        val row = this
        FormaContent(style) { row.content() }
    }
}

@Composable
internal fun FormaText(text: String, modifier: Modifier, style: FormaStyle) {
    val semantics = if (style.heading == null) Modifier else Modifier.semantics { heading() }
    Text(text, modifier.then(semantics), style = style.text(LocalTextStyle.current))
}

@Composable
internal fun FormaIcon(image: ImageVector, label: String?, modifier: Modifier, style: FormaStyle) {
    val size = Modifier.size(style.width ?: image.defaultWidth, style.height ?: image.defaultHeight)
    Icon(image, label, modifier.then(size), tint = style.foreground ?: LocalContentColor.current)
}

@Composable
internal fun FormaAvatar(label: String, modifier: Modifier, style: FormaStyle, content: @Composable () -> Unit) {
    Box(
        modifier
            .clearAndSetSemantics { contentDescription = label; role = Role.Image }
            .size(style.width ?: 40.dp, style.height ?: 40.dp)
            .formaBox(style, style.background, style.borderColor)
            .clip(style.shape),
        contentAlignment = Alignment.Center,
    ) { FormaContent(style, content) }
}

@Composable
internal fun FormaCard(modifier: Modifier, style: FormaStyle, content: @Composable RowScope.() -> Unit) {
    Row(
        modifier.formaBox(style, style.background, style.borderColor).padding(style.padding),
        horizontalArrangement = Arrangement.spacedBy(style.gap ?: 0.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        val row = this
        FormaContent(style) { row.content() }
    }
}

@Composable
internal fun FormaInput(
    state: TextFieldState, label: String, modifier: Modifier, enabled: Boolean, placeholder: String,
    keyboardOptions: KeyboardOptions, secure: Boolean, styles: (Set<FormaState>) -> FormaStyle,
) {
    val source = remember { MutableInteractionSource() }
    val style = styles(states(source, enabled))
    val text = style.text(LocalTextStyle.current)
    val cursor = SolidColor(style.foreground ?: LocalContentColor.current)
    val box = modifier
        .semantics { contentDescription = label }
        .hoverable(source, enabled)
        .formaBox(style, animated(style.background, style), animated(style.borderColor, style))
        .padding(style.padding)
    val decorator = TextFieldDecorator { field ->
        Box {
            val faded = text.copy(color = cursor.value.copy(alpha = 0.6f))
            if (state.text.isEmpty()) Text(placeholder, Modifier.clearAndSetSemantics {}, style = faded)
            field()
        }
    }
    if (secure) {
        BasicSecureTextField(
            state, box, enabled, textStyle = text, interactionSource = source, cursorBrush = cursor, decorator = decorator,
        )
    } else {
        BasicTextField(
            state, box, enabled, textStyle = text, keyboardOptions = keyboardOptions,
            lineLimits = TextFieldLineLimits.SingleLine, interactionSource = source, cursorBrush = cursor, decorator = decorator,
        )
    }
}

@Composable
internal fun FormaCheckbox(
    checked: Boolean, onCheckedChange: (Boolean) -> Unit, modifier: Modifier, enabled: Boolean,
    styles: (Set<FormaState>) -> FormaStyle, content: @Composable RowScope.() -> Unit,
) {
    val source = remember { MutableInteractionSource() }
    val style = styles(states(source, enabled, checked))
    Row(
        modifier.toggleable(checked, source, null, enabled, Role.Checkbox, onCheckedChange).hoverable(source, enabled).defaultMinSize(minHeight = 48.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.size(style.width ?: 20.dp, style.height ?: 20.dp).formaBox(style, style.background, style.borderColor),
            contentAlignment = Alignment.Center,
        ) {
            val size = Modifier.size((style.width ?: 20.dp) * 0.6f, (style.height ?: 20.dp) * 0.6f)
            if (checked) Icon(checkMark, null, size, tint = style.foreground ?: LocalContentColor.current)
        }
        content()
    }
}

private val checkMark: ImageVector by lazy { formaIcon("check", 100f, 100f, PathFillType.NonZero, "M14 44L0 65L50 100L100 16L80 0L43 62Z") }

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun FormaSlider(
    value: Float, onValueChange: (Float) -> Unit, modifier: Modifier, enabled: Boolean,
    valueRange: ClosedFloatingPointRange<Float>, steps: Int, styles: (Set<FormaState>) -> FormaStyle,
) {
    val style = styles(if (enabled) emptySet() else setOf(FormaState.Disabled))
    val accent = style.accent ?: LocalContentColor.current
    val track = style.background ?: accent.copy(alpha = 0.3f)
    val height = style.height ?: 4.dp
    val state = remember(valueRange, steps) { SliderState(value, steps, valueRange) }
    state.value = value
    Slider(
        state, onValueChange, modifier, enabled,
        thumb = {
            Box(Modifier.size(max(height, 16.dp)).background(style.foreground ?: accent, CircleShape).border(2.dp, accent, CircleShape))
        },
        track = {
            LinearProgressIndicator(
                { it.coercedValueAsFraction }, Modifier.height(height).clip(CircleShape).clearAndSetSemantics {},
                accent, track, gapSize = 0.dp, drawStopIndicator = {},
            )
        },
    )
}

@Composable
internal fun FormaProgress(progress: (() -> Float)?, modifier: Modifier, style: FormaStyle) {
    val bar = modifier.height(style.height ?: 4.dp).clip(style.shape)
    val accent = style.accent ?: LocalContentColor.current
    val track = style.background ?: Color.Transparent
    if (progress == null) LinearProgressIndicator(bar, accent, track, gapSize = 0.dp)
    else LinearProgressIndicator(progress, bar, accent, track, gapSize = 0.dp, drawStopIndicator = {})
}

@Composable
internal fun FormaSeparator(vertical: Boolean, modifier: Modifier, style: FormaStyle) {
    val color = style.borderColor ?: LocalContentColor.current
    if (vertical) VerticalDivider(modifier, style.borderWidth ?: 1.dp, color)
    else HorizontalDivider(modifier, style.borderWidth ?: 1.dp, color)
}

internal fun formaIcon(name: String, width: Float, height: Float, fill: PathFillType, path: String): ImageVector =
    ImageVector.Builder(name, width.dp, height.dp, width, height)
        .addPath(addPathNodes(path), fill, fill = SolidColor(Color.Black))
        .build()
