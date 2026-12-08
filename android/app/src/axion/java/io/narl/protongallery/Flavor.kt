package io.narl.protongallery

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalInspectionMode
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import io.narl.protongallery.bridge.GalleryEngine
import io.narl.protongallery.bridge.checkServer
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay

/**
 * What differs between the `proton` and `axion` flavours. This is the Axion
 * build: besides Proton it signs in to self-hosted Axion servers, and wears
 * Axion's colours and icon. Axion is not Proton; see the README.
 */
object Flavor {
    /** Signs in to [server]: empty or a Proton address is Proton, anything else an Axion server. */
    fun signIn(engine: GalleryEngine, server: String, username: String, password: String) =
        engine.signInAt(server, username, password)

    /** The host of the Axion server the account is on; `null` for Proton. */
    fun accountServer(engine: GalleryEngine): String? = engine.accountServerHost()

    /**
     * "Self-hosted Axion server…" and, once chosen, the address with a note:
     * what is wrong with it, or the name the server answers with.
     */
    @Composable
    fun ServerField(server: String, onServer: (String) -> Unit, enabled: Boolean) {
        var open by rememberSaveable { mutableStateOf(server.isNotEmpty()) }
        var address by rememberSaveable { mutableStateOf(server) }
        var name by remember(address) { mutableStateOf<String?>(null) }
        val check = remember(address) { if (address.isNotBlank()) checkServer(address) else null }
        val context = LocalContext.current
        val preview = LocalInspectionMode.current
        if (open && !preview && check != null && check.axion && check.error == null) {
            LaunchedEffect(address) {
                delay(500)
                name = try { GalleryRepository.get(context).native { it.serverName(address) } }
                    catch (cancel: CancellationException) { throw cancel }
                    catch (_: Exception) { null }
            }
        }
        if (open) {
            val note = when {
                check?.error != null -> check.error
                name != null && check?.plaintext == true -> "Signing in to $name. Plain http sends your session unencrypted; photos stay end-to-end encrypted."
                name != null -> "Signing in to $name."
                check?.plaintext == true -> "Plain http sends your session unencrypted. Photos stay end-to-end encrypted."
                else -> null
            }
            OutlinedTextField(address, { address = it.take(512); onServer(address) }, label = { Text("Axion server") },
                placeholder = { Text("https://drive.example.org") },
                modifier = Modifier.fillMaxWidth(), enabled = enabled, singleLine = true,
                isError = check?.error != null,
                supportingText = note?.let { { Text(it) } },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Next),
                shape = MaterialTheme.shapes.medium)
            Spacer(Modifier.height(12.dp))
        }
        TextButton(onClick = { open = !open; onServer(if (open) address else "") }, enabled = enabled) {
            Text(if (open) "Use Proton instead" else "Self-hosted Axion server…")
        }
        Spacer(Modifier.height(12.dp))
    }

    fun serverReady(server: String) = server.isBlank() || checkServer(server).error == null

    /*
     * Axion's colours: the server's web app tokens (`web/app/css/tokens.css`
     * in Axion). Magenta for the decisions, near-neutral greys for the page.
     */
    fun colors(dark: Boolean, suite: ColorScheme) = if (dark) suite.copy(
        primary = Color(0xFFFF5C9E), primaryContainer = Color(0xFF4A1630), onPrimaryContainer = Color(0xFFFFD6E8),
        secondaryContainer = Color(0xFF4A1630), onSecondaryContainer = Color(0xFFFFD6E8),
        background = Color(0xFF100E10), surface = Color(0xFF191719), onSurfaceVariant = Color(0xFFBFB5BC),
        surfaceVariant = Color(0xFF242124), outline = Color(0xFF80767D), outlineVariant = Color(0xFF383337),
        surfaceContainerLowest = Color(0xFF0B0A0B), surfaceContainerLow = Color(0xFF191719),
        surfaceContainer = Color(0xFF242124), surfaceContainerHigh = Color(0xFF2C282B),
        surfaceContainerHighest = Color(0xFF383337), surfaceDim = Color(0xFF100E10), surfaceBright = Color(0xFF433D41),
        inversePrimary = Color(0xFFB40055),
    ) else suite.copy(
        primary = Color(0xFFB40055), primaryContainer = Color(0xFFFFE6F1), onPrimaryContainer = Color(0xFF5C0128),
        secondaryContainer = Color(0xFFFFE6F1), onSecondaryContainer = Color(0xFF5C0128),
        background = Color(0xFFFAF9FA), onBackground = Color(0xFF201B20), onSurface = Color(0xFF201B20),
        surfaceVariant = Color(0xFFF5F4F5), onSurfaceVariant = Color(0xFF60575D),
        outline = Color(0xFF8A8088), outlineVariant = Color(0xFFE4DFE2),
        surfaceContainerLow = Color(0xFFF5F4F5), surfaceContainer = Color(0xFFEFEDEF),
        surfaceContainerHigh = Color(0xFFE9E6E9), surfaceContainerHighest = Color(0xFFE4DFE2), surfaceDim = Color(0xFFE4DFE2),
        inversePrimary = Color(0xFFFF8CC0),
    )

    /** Axion's magenta where the suite wears violet. */
    fun brand(dark: Boolean, suite: Brand) = suite.copy(accent = Color(0xFFE8005F))
}
