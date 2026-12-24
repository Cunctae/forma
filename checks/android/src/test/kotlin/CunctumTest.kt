import android.graphics.Bitmap
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import cunctum.*
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w480dp-h1000dp-xhdpi")
class CunctumTest {
    @get:Rule val rule = createComposeRule()

    /** The color at a relative position inside a component. */
    private fun colorOf(tag: String, x: Float, y: Float): String {
        val pixels = rule.onNodeWithTag(tag, useUnmergedTree = true).captureToImage().toPixelMap()
        return "%06X".format(pixels[(pixels.width * x).toInt(), (pixels.height * y).toInt()].toArgb() and 0xFFFFFF)
    }

    @Test fun everyComponent() {
        val text = TextFieldState()
        val password = TextFieldState("secret")
        var checked by mutableStateOf(false)
        var volume by mutableStateOf(0.25f)
        var clicks = 0
        rule.setContent {
            Column(Modifier.background(Color.White).padding(24.dp), Arrangement.spacedBy(16.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    CunctumButton({ clicks++ }) { Text("Save") }
                    CunctumButton({}, Modifier.testTag("filled"), size = CunctumButtonSize.Medium, variant = CunctumButtonVariant.Filled) { Text("Filled") }
                    CunctumButton({ clicks++ }, Modifier.testTag("disabled"), enabled = false, variant = CunctumButtonVariant.Filled) { Text("Disabled") }
                }
                CunctumInput(text, "Email", placeholder = "Email address")
                CunctumInput(password, "Password", secure = true)
                CunctumCheckbox(checked, { checked = it }, Modifier.testTag("checkbox")) { Text("Agree") }
                CunctumSlider(volume, { volume = it })
                CunctumLabel("Heading", kind = CunctumLabelKind.H1)
                CunctumLabel("Small text", kind = CunctumLabelKind.P12)
                Row { CunctumIconName.entries.forEach { CunctumIcon(it, it.name) } }
                CunctumCard {
                    CunctumAvatar("Ada", Modifier.testTag("avatar"), size = CunctumAvatarSize.Medium) { Text("🥸") }
                    Column { CunctumLabel("Title", kind = CunctumLabelKind.H2); CunctumLabel("Description") }
                    CunctumSeparator(Modifier.height(40.dp), vertical = true)
                }
                CunctumProgress({ 0.5f }, Modifier.width(200.dp).testTag("progress"))
                CunctumSeparator(Modifier.testTag("separator"))
            }
        }
        rule.onNodeWithText("Save").performClick()
        rule.onNodeWithText("Disabled").assertIsNotEnabled().performClick()
        assertEquals(1, clicks)
        rule.onNodeWithContentDescription("Email").performTextInput("ada")
        assertEquals("ada", text.text.toString())
        rule.onNodeWithContentDescription("Password").assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Password))
        rule.onNodeWithTag("checkbox").performClick().assertIsOn().assertHeightIsAtLeast(48.dp)
        rule.onNodeWithText("Heading").assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        rule.onNodeWithText("Small text").assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.Heading))
        rule.onNodeWithContentDescription("Ada").assertWidthIsEqualTo(64.dp)
        rule.onNodeWithContentDescription("Search").assertWidthIsEqualTo(15.dp)

        System.getProperty("java.io.tmpdir")?.let { folder ->
            File(folder, "forma-android.png").outputStream().use {
                rule.onRoot().captureToImage().asAndroidBitmap().compress(Bitmap.CompressFormat.PNG, 100, it)
            }
        }
        assertEquals("943E0D", colorOf("filled", 0.15f, 0.5f))
        assertEquals("FAFAFA", colorOf("disabled", 0.12f, 0.5f))
        assertEquals("64B5F6", colorOf("avatar", 0.5f, 0.1f))
        assertEquals("A80A00", colorOf("progress", 0.25f, 0.5f))
        assertEquals("FFEBEE", colorOf("progress", 0.75f, 0.5f))
        assertEquals("A80A00", colorOf("separator", 0.5f, 0.5f))
    }
}
