package com.chiefdownloadofficer.android

/**
 * A page's link to another app (an `intent:` link, "open in app") that one of CDO's own entries
 * would take: its web address (a file's link with its type, which CDO's download entry takes,
 * or a page's) would come back to CDO's own Add link or start its browser again over itself.
 * CDO's browser is the browser, so such an address opens in the tab instead, as a link tapped
 * there does: a page loads, a file goes through the browser's own download sheet, which asks.
 * A link that names another app (its package) still goes to that app; one only CDO's other
 * entries take (a magnet link) is CDO's as before.
 *
 * Plain Kotlin (no Android class), so it can be checked on a computer's JVM.
 */
object OwnLinks {
    private const val VIEW = "android.intent.action.VIEW"
    private val WEB = setOf("http", "https")

    /**
     * Whether a tapped link to another app opens in the tab: its intent's `action` and its
     * address's `scheme`, and the packages of the activities it would start (`resolvers`), CDO's
     * being `own`.
     */
    fun inTab(action: String?, scheme: String?, resolvers: List<String>, own: String): Boolean =
        (action == null || action == VIEW) &&
            scheme?.lowercase() in WEB &&
            resolvers.any { it == own }
}
