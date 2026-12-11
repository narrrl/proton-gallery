package io.narl.protongallery

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlin.math.roundToInt

/**
 * Where every grid row starts, in pixels from the first row, so the scrubber
 * maps a scroll position to a row and back without measuring rows that are
 * not on screen. `tops` holds one more entry than there are rows: the end.
 */
class ScrubIndex(val tops: IntArray, val ticks: List<ScrubTick>, private val label: (Int) -> String?) {
    val rows: Int get() = tops.size - 1
    val total: Int get() = tops.last()

    /** The row at `position` pixels down the grid. */
    fun rowAt(position: Int): Int = rowAt(tops, position)

    /** The date heading of `row`, as the grid labels it at this size. */
    fun label(row: Int): String? = if (row in 0 until rows) label.invoke(row) else null

    companion object {
        /** `heights` of the rows in order; `gap` between each two. */
        fun tops(heights: IntArray, gap: Int): IntArray {
            val tops = IntArray(heights.size + 1)
            for (row in heights.indices) tops[row + 1] = tops[row] + heights[row] + gap
            return tops
        }

        /** The last row starting at or above `position`. */
        fun rowAt(tops: IntArray, position: Int): Int {
            val rows = tops.size - 1
            if (rows <= 0) return 0
            var low = 0; var high = rows - 1
            while (low < high) {
                val mid = (low + high + 1) / 2
                if (tops[mid] <= position) low = mid else high = mid - 1
            }
            return low
        }

        /** Keep the ticks at least `space` apart on a track `track` high,
         * scrolling `range` pixels; earlier (newer) ticks win. */
        fun thin(ticks: List<ScrubTick>, tops: IntArray, range: Int, track: Float, space: Float): List<Pair<ScrubTick, Float>> {
            val kept = ArrayList<Pair<ScrubTick, Float>>()
            var last = Float.NEGATIVE_INFINITY
            for (tick in ticks) {
                val at = (tops[tick.row].toFloat() / range.coerceAtLeast(1)).coerceIn(0f, 1f) * track
                if (at - last >= space) { kept += tick to at; last = at }
            }
            return kept
        }
    }
}

/** A year starting at `row`. */
data class ScrubTick(val row: Int, val label: String)

/** How far down the grid the first visible row is, in pixels. */
private fun LazyListState.position(index: ScrubIndex, leading: Int): Int {
    val row = firstVisibleItemIndex - leading
    if (row < 0) return 0
    if (row >= index.rows) return index.total
    return index.tops[row] + firstVisibleItemScrollOffset
}

/**
 * A slim handle at the right edge for crossing a long grid quickly. It shows
 * only while the grid scrolls and fades soon after. Dragging it shows the date
 * under the finger, as the grid's headings name it at this size, and the years
 * along the track; a tick runs through the phone at each new date. Away from
 * the handle the edge stays the grid's, so it never takes a scroll or a tap
 * meant for the photos.
 */
@Composable
fun GridScrubber(
    index: ScrubIndex, scroll: LazyListState, leading: Int, viewport: Int,
    contentPadding: PaddingValues, enabled: Boolean, modifier: Modifier = Modifier,
) {
    val range = (index.total - viewport).coerceAtLeast(1)
    // Short grids scroll fine without it.
    if (!enabled || index.total < viewport * 3) return
    val density = LocalDensity.current
    val haptics = LocalHapticFeedback.current
    var dragging by remember { mutableStateOf(false) }
    var shown by remember { mutableStateOf(false) }
    val moving = scroll.isScrollInProgress
    LaunchedEffect(moving, dragging) {
        if (moving || dragging) shown = true
        else { delay(1200); shown = false }
    }
    var track by remember { mutableIntStateOf(0) }
    val thumbHeight = with(density) { 44.dp.roundToPx() }
    val travel = (track - thumbHeight).coerceAtLeast(1)
    // While dragging the handle follows the finger, not the rows that land.
    var dragFraction by remember { mutableFloatStateOf(0f) }
    val fraction = { if (dragging) dragFraction else (scroll.position(index, leading).toFloat() / range).coerceIn(0f, 1f) }
    fun jump(to: Float) {
        val target = (to.coerceIn(0f, 1f) * range).roundToInt()
        if (to <= 0f) { scroll.requestScrollToItem(0); return }
        val row = index.rowAt(target)
        scroll.requestScrollToItem(leading + row, target - index.tops[row])
    }
    val topRow by remember(index, leading) { derivedStateOf { (scroll.firstVisibleItemIndex - leading).coerceIn(0, maxOf(0, index.rows - 1)) } }
    val label = index.label(topRow) ?: index.label(topRow + 1)
    LaunchedEffect(label) { if (dragging && label != null) haptics.performHapticFeedback(HapticFeedbackType.SegmentTick) }
    val width by animateDpAsState(if (dragging) 6.dp else 4.dp, label = "scrubber width")
    val layoutDirection = androidx.compose.ui.platform.LocalLayoutDirection.current
    Box(modifier.fillMaxHeight().width(160.dp)
        .padding(top = contentPadding.calculateTopPadding() + 8.dp, bottom = contentPadding.calculateBottomPadding() + 8.dp,
            end = contentPadding.calculateEndPadding(layoutDirection))
        .onSizeChanged { track = it.height }) {
        // The years, only while dragging.
        if (dragging) {
            val space = with(density) { 22.dp.toPx() }
            val ticks = remember(index, range, travel) { ScrubIndex.thin(index.ticks, index.tops, range, travel.toFloat(), space) }
            for ((tick, at) in ticks) {
                Text(tick.label, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.align(Alignment.TopEnd).offset { IntOffset(-with(density) { 20.dp.roundToPx() }, (at + thumbHeight / 2f).roundToInt() - with(density) { 7.dp.roundToPx() }) }
                        .clip(MaterialTheme.shapes.extraSmall).background(MaterialTheme.colorScheme.surface.copy(alpha = 0.85f))
                        .padding(horizontal = 4.dp))
            }
        }
        AnimatedVisibility(shown, Modifier.align(Alignment.TopEnd).offset { IntOffset(0, (fraction() * travel).roundToInt()) },
            enter = fadeIn(tween(150)), exit = fadeOut(tween(300))) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (dragging && label != null) Surface(shape = Pill, color = MaterialTheme.colorScheme.inverseSurface, shadowElevation = 2.dp,
                    modifier = Modifier.padding(end = 8.dp)) {
                    Text(label, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.inverseOnSurface,
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp), maxLines = 1)
                }
                // A wide target around a narrow handle.
                Box(Modifier.width(24.dp).height(with(density) { thumbHeight.toDp() })
                    .semantics {
                        contentDescription = if (label != null) "Scroll to date, $label" else "Scroll to date"
                        customActions = listOf(
                            CustomAccessibilityAction("Previous year") {
                                val tick = index.ticks.lastOrNull { it.row < topRow } ?: return@CustomAccessibilityAction false
                                scroll.requestScrollToItem(leading + tick.row); true
                            },
                            CustomAccessibilityAction("Next year") {
                                val tick = index.ticks.firstOrNull { it.row > topRow } ?: return@CustomAccessibilityAction false
                                scroll.requestScrollToItem(leading + tick.row); true
                            },
                        )
                    }
                    .pointerInput(index, range, travel) {
                        detectVerticalDragGestures(
                            onDragStart = { dragFraction = fraction(); dragging = true },
                            onDragEnd = { dragging = false },
                            onDragCancel = { dragging = false },
                        ) { change, amount ->
                            change.consume()
                            dragFraction = (dragFraction + amount / travel).coerceIn(0f, 1f)
                            jump(dragFraction)
                        }
                    }, contentAlignment = Alignment.CenterEnd) {
                    Box(Modifier.padding(end = 3.dp).width(width).fillMaxHeight().clip(Pill)
                        .background(MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = if (dragging) 0.9f else 0.6f)))
                }
            }
        }
    }
}
