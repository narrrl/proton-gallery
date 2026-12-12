package io.narl.protongallery

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.launch
import io.narl.protongallery.bridge.GalleryException
import io.narl.protongallery.bridge.TrashOutcome
import io.narl.protongallery.bridge.TrashedItem

/** What the trash screen asks of the engine. Each call throws on failure. */
data class TrashActions(
    val list: suspend () -> List<TrashedItem> = { emptyList() },
    val restore: suspend (List<String>) -> TrashOutcome = { TrashOutcome(0u, 0u) },
    val delete: suspend (List<String>) -> TrashOutcome = { TrashOutcome(0u, 0u) },
    /** Restored photos come back with the next sync. */
    val restored: () -> Unit = {},
)

/**
 * The Proton trash: photos and videos deleted from this app or another,
 * restored or deleted for good here. On an Axion server it also lists
 * photos deleted from hidden albums, which Proton's trash leaves out.
 */
@Composable
fun TrashScreen(actions: TrashActions, onClose: () -> Unit) {
    val items = remember { mutableStateListOf<TrashedItem>() }
    val selected = remember { mutableStateListOf<String>() }
    var loading by remember { mutableStateOf(true) }
    var busy by remember { mutableStateOf(false) }
    var message by remember { mutableStateOf<String?>(null) }
    var confirmDelete by remember { mutableStateOf(false) }
    var reload by remember { mutableIntStateOf(0) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(reload) {
        loading = true
        message = runCatching { actions.list() }.fold(
            { items.clear(); items.addAll(it); selected.retainAll(it.map(TrashedItem::assetKey).toSet()); null },
            { (it as? GalleryException.Operation)?.detail ?: "Couldn’t load the trash. Try again." },
        )
        loading = false
    }
    fun run(restore: Boolean) {
        val keys = selected.toList()
        busy = true
        scope.launch {
            message = runCatching { if (restore) actions.restore(keys) else actions.delete(keys) }.fold(
                { outcome ->
                    if (restore && outcome.trashed > 0u) actions.restored()
                    val done = outcome.trashed.toInt()
                    when {
                        outcome.failed > 0u -> "${outcome.failed} couldn’t be ${if (restore) "restored" else "deleted"}. Try again."
                        restore -> if (done == 1) "Restored" else "Restored $done items"
                        else -> if (done == 1) "Deleted for good" else "Deleted $done items for good"
                    }
                },
                { (it as? GalleryException.Operation)?.detail ?: "Something went wrong. Try again." },
            )
            selected.clear()
            busy = false
            reload++
        }
    }
    val dates = remember { java.text.DateFormat.getDateInstance(java.text.DateFormat.MEDIUM) }
    Dialog(onDismissRequest = onClose, properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {
        Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
            Column(Modifier.safeDrawingPadding()) {
                Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("Proton trash", style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f))
                    TextButton(onClick = onClose) { Text("Done") }
                }
                message?.let { Text(it, modifier = Modifier.padding(horizontal = 16.dp), style = MaterialTheme.typography.bodyMedium) }
                Box(Modifier.weight(1f).fillMaxWidth()) {
                    when {
                        loading && items.isEmpty() -> CircularProgressIndicator(Modifier.align(Alignment.Center))
                        items.isEmpty() -> Text("The trash is empty.", Modifier.align(Alignment.Center))
                        else -> LazyColumn(Modifier.fillMaxSize()) {
                            items(items, key = { it.assetKey }) { item ->
                                val checked = item.assetKey in selected
                                Row(Modifier.fillMaxWidth().clickable(enabled = !busy) {
                                    if (checked) selected.remove(item.assetKey) else selected.add(item.assetKey)
                                }.padding(horizontal = 8.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                                    Checkbox(checked = checked, onCheckedChange = null, modifier = Modifier.padding(8.dp))
                                    Column(Modifier.weight(1f)) {
                                        Text(item.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                        val detail = listOfNotNull(
                                            item.capturedAt?.let { "Taken ${dates.format(java.util.Date(it * 1000))}" },
                                            item.trashedAt?.let { "deleted ${dates.format(java.util.Date(it * 1000))}" },
                                            if (item.hidden) "from a hidden album" else null,
                                        ).joinToString(" · ")
                                        if (detail.isNotEmpty()) Text(detail, style = MaterialTheme.typography.bodySmall)
                                    }
                                }
                            }
                        }
                    }
                }
                Row(Modifier.fillMaxWidth().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    TextButton(onClick = { if (selected.size == items.size) selected.clear() else { selected.clear(); selected.addAll(items.map(TrashedItem::assetKey)) } },
                        enabled = items.isNotEmpty() && !busy) { Text(if (selected.size == items.size && items.isNotEmpty()) "Select none" else "Select all") }
                    Box(Modifier.weight(1f))
                    TextButton(onClick = { confirmDelete = true }, enabled = selected.isNotEmpty() && !busy) {
                        Text("Delete", color = MaterialTheme.colorScheme.error)
                    }
                    FilledTonalButton(onClick = { run(restore = true) }, enabled = selected.isNotEmpty() && !busy, shape = Pill) {
                        Text("Restore")
                    }
                }
            }
        }
    }
    if (confirmDelete) AlertDialog(
        onDismissRequest = { confirmDelete = false },
        title = { Text(if (selected.size == 1) "Delete for good?" else "Delete ${selected.size} items for good?") },
        text = { Text("They can’t be restored afterwards, here or in Proton’s apps.") },
        confirmButton = { TextButton(onClick = { confirmDelete = false; run(restore = false) }) { Text("Delete", color = MaterialTheme.colorScheme.error) } },
        dismissButton = { TextButton(onClick = { confirmDelete = false }) { Text("Cancel") } },
    )
}
