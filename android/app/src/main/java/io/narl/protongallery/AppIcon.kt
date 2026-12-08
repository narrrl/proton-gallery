package io.narl.protongallery

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager

/**
 * Which launcher icon shows: the Proton one, or the Axion one while the
 * account is on a self-hosted server.
 *
 * The icon is an `<activity-alias>` per brand in the manifest, both pointing at
 * `MainActivity`; exactly one is enabled. Switching is applied when the app
 * leaves the foreground ([MainActivity.onStop]): some
 * launchers restart an app whose launcher entry changes, and some drop a
 * home-screen shortcut to the entry that went away, neither of which should
 * happen under a viewer's thumb.
 */
object AppIcon {
    private const val PROTON = "io.narl.protongallery.LauncherProton"
    private const val AXION = "io.narl.protongallery.LauncherAxion"

    /** Enable the alias for [axion], and disable the other, if not already so. */
    fun apply(context: Context, axion: Boolean) {
        val packages = context.packageManager
        val wanted = ComponentName(context.packageName, if (axion) AXION else PROTON)
        val other = ComponentName(context.packageName, if (axion) PROTON else AXION)
        if (enabled(packages, wanted, default = !axion) && !enabled(packages, other, default = axion)) return
        packages.setComponentEnabledSetting(
            wanted,
            PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
            PackageManager.DONT_KILL_APP,
        )
        packages.setComponentEnabledSetting(
            other,
            PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
            PackageManager.DONT_KILL_APP,
        )
    }

    /** Whether a component is on, reading "as in the manifest" as [default]. */
    private fun enabled(packages: PackageManager, component: ComponentName, default: Boolean): Boolean =
        when (packages.getComponentEnabledSetting(component)) {
            PackageManager.COMPONENT_ENABLED_STATE_ENABLED -> true
            PackageManager.COMPONENT_ENABLED_STATE_DEFAULT -> default
            else -> false
        }
}
