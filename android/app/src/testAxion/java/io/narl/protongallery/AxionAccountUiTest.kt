package io.narl.protongallery

import androidx.compose.ui.test.*
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalInspectionMode
import androidx.compose.ui.test.junit4.createComposeRule
import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The Axion flavour's sign-in: Proton by default, an Axion server when chosen. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [34], qualifiers = "w412dp-h892dp-xxhdpi")
class AxionAccountUiTest {
    @get:Rule val compose = createComposeRule()
    @Test fun an_axion_sign_in_checks_the_address_and_signs_in_there() {
        var submitted: Triple<String, String, String>? = null
        // Inspection mode: the field doesn't ask a real server for its name.
        compose.setContent { CompositionLocalProvider(LocalInspectionMode provides true) { GalleryTheme(ThemeMode.Dark) {
            AccountScreen(AccountState(visible = true), {}, { server, username, password -> submitted = Triple(server, username, password) },
                {}, {}, {}, {}, {})
        } } }
        compose.onNodeWithText("Self-hosted Axion server…").performClick()
        compose.onNodeWithText("Email or username").performTextInput("fixture-user")
        compose.onNodeWithText("Password").performTextInput("fixture-password")
        compose.onNodeWithText("Axion server").performTextInput("drive.example.org")
        compose.onNodeWithText("Sign in").assertIsNotEnabled()
        compose.onNodeWithText("A server address starts with https:// or http://.").assertIsDisplayed()
        compose.onNodeWithText("Axion server").performTextClearance()
        compose.onNodeWithText("Axion server").performTextInput("https://drive.example.org")
        compose.onNodeWithText("Sign in").performClick()
        assertEquals(Triple("https://drive.example.org", "fixture-user", "fixture-password"), submitted)
    }
    @Test fun proton_stays_the_default() {
        var server: String? = null
        // Inspection mode: the field doesn't ask a real server for its name.
        compose.setContent { CompositionLocalProvider(LocalInspectionMode provides true) { GalleryTheme(ThemeMode.Dark) {
            AccountScreen(AccountState(visible = true), {}, { s, _, _ -> server = s }, {}, {}, {}, {}, {})
        } } }
        compose.onNodeWithText("Email or username").performTextInput("fixture-user")
        compose.onNodeWithText("Password").performTextInput("fixture-password")
        compose.onNodeWithText("Sign in").performClick()
        assertEquals("", server)
    }
}
