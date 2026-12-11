package io.narl.protongallery

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.narl.protongallery.bridge.KindFilter
import io.narl.protongallery.bridge.OutlineFilter
import io.narl.protongallery.bridge.StorageFilter

/** Shows everything. */
val NoFilter = OutlineFilter(KindFilter.ANY, StorageFilter.ANY, false)

val OutlineFilter.active: Boolean get() = this != NoFilter

/** Where a filter can apply: the Photos timeline and the media of an album. */
fun GalleryLocation.filterable(): Boolean =
    nativeView() != null && section != GallerySection.Device

/** Only the Photos timeline mixes phone and Proton media. */
fun GalleryLocation.filtersStorage(): Boolean = section == GallerySection.Photos && album == null

private fun KindFilter.label(): String = when (this) {
    KindFilter.ANY -> "All"
    KindFilter.PHOTOS -> "Photos"
    KindFilter.VIDEOS -> "Videos"
    KindFilter.SCREENSHOTS -> "Screenshots"
    KindFilter.PANORAMAS -> "Panoramas"
}

private fun StorageFilter.label(): String = when (this) {
    StorageFilter.ANY -> "All"
    StorageFilter.PHONE_ONLY -> "Only on this phone"
    StorageFilter.IN_PROTON -> "In Proton"
}

/** What a filter keeps, in a few words: "Videos · Only on this phone". */
fun OutlineFilter.summary(): String = buildList {
    if (kind != KindFilter.ANY) add(kind.label())
    if (storage != StorageFilter.ANY) add(storage.label())
    if (favorites) add("Favorites")
}.joinToString(" · ")

/** Choose what the grid shows. Changes apply at once; nothing is saved. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FilterSheet(filter: OutlineFilter, storage: Boolean, onFilter: (OutlineFilter) -> Unit, onDismiss: () -> Unit) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(Modifier.fillMaxWidth().padding(bottom = 24.dp)) {
            Row(Modifier.fillMaxWidth().padding(start = 24.dp, end = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                Text("Filter", Modifier.weight(1f), style = MaterialTheme.typography.titleLarge)
                if (filter.active) TextButton(onClick = { onFilter(NoFilter) }) { Text("Reset") }
            }
            FilterGroup("Show") {
                KindFilter.entries.forEach { kind ->
                    FilterChip(selected = filter.kind == kind, onClick = { onFilter(filter.copy(kind = kind)) }, label = { Text(kind.label()) })
                }
            }
            if (storage) FilterGroup("Stored") {
                StorageFilter.entries.forEach { place ->
                    FilterChip(selected = filter.storage == place, onClick = { onFilter(filter.copy(storage = place)) }, label = { Text(place.label()) })
                }
            }
            ListItem(
                headlineContent = { Text("Favorites only") },
                trailingContent = { Switch(filter.favorites, onCheckedChange = { onFilter(filter.copy(favorites = it)) }) },
                colors = ListItemDefaults.colors(containerColor = androidx.compose.ui.graphics.Color.Transparent),
                modifier = Modifier.padding(horizontal = 8.dp),
            )
        }
    }
}

@Composable
private fun FilterGroup(title: String, chips: @Composable RowScope.() -> Unit) {
    Text(title, style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(start = 24.dp, end = 24.dp, top = 16.dp, bottom = 4.dp))
    Row(Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 24.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp), content = chips)
}

/** The active filter at the top of the grid; it scrolls away with the photos. */
@Composable
fun ActiveFilterRow(filter: OutlineFilter, onClear: () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp)) {
        InputChip(selected = true, onClick = onClear, label = { Text(filter.summary()) },
            trailingIcon = { Icon(Icons.Outlined.Close, "Clear filter", Modifier.size(InputChipDefaults.IconSize)) })
    }
}
