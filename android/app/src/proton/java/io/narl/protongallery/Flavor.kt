package io.narl.protongallery

import androidx.compose.material3.ColorScheme
import androidx.compose.runtime.Composable
import io.narl.protongallery.bridge.GalleryEngine

/**
 * What differs between the `proton` and `axion` flavours. This is the Proton
 * build: it signs in to Proton only and wears the suite's colours. The Axion
 * build's counterpart is in `src/axion`.
 */
object Flavor {
    /** Signs in to Proton; [server] is always empty here. */
    fun signIn(engine: GalleryEngine, server: String, username: String, password: String) =
        engine.signIn(username, password)

    /** The server the account is on, when it isn't Proton: never, here. */
    fun accountServer(engine: GalleryEngine): String? = null

    /** The Proton build has no server field. */
    @Composable
    fun ServerField(server: String, onServer: (String) -> Unit, enabled: Boolean) = Unit

    fun serverReady(server: String) = true

    fun colors(dark: Boolean, suite: ColorScheme) = suite
    fun brand(dark: Boolean, suite: Brand) = suite
}
