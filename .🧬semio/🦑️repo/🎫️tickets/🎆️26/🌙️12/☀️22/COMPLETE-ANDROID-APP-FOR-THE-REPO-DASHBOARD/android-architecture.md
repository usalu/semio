# Android app: architecture and ownership

Stack: Kotlin 2.5, Jetpack Compose (foundation + ui; material3 only for ripple-free primitives we cannot get from foundation, never its look), coroutines/Flow, kotlinx.serialization, lifecycle ViewModel, HttpsURLConnection as the system HTTP client. minSdk 26, target 37. No DI library, no navigation library, no image library.

Root: `📱️mobile/android/app/src/main/kotlin/fleet/` (package `fleet` + sub-package per folder). The old `src/main/java/fleet` is replaced completely, not adapted.

| Folder | Owner | Content |
| --- | --- | --- |
| `kit/` | A1 | theme, tokens, components |
| `wire/` | A1 | `Api`, `Connection`, `Vault`, models of gateway tasks/commands |
| `app/` | A1 | `MainActivity`, `Shell`, `Destination`, `Session` (view model), connect screen |
| `tasks/`, `launch/` | A1 | task list, output terminal, agent jobs, launcher |
| `fleet/` | A2 | models and screens: overview, machines, machine detail, topology, history, AI accounts, events, fleet snapshot |
| `code/` | A2 | codebase: workers, packages, dependency canvas, builds, health, timings, caches, artifacts |
| `plane/` | A3 | tickets, goals, claims, agents, blockers |
| `files/` | A3 | browser, editor, recovery, history |
| `settings/` | A3 | app settings, dashboard preferences, key bindings, daemon, diagnostics |

Resources: each owner has its own string files `res/values/<area>.xml` and `res/values-de/<area>.xml`, names prefixed `<area>_`. `res/values/strings.xml` is A1's. Fixtures: `📱️mobile/tests/*.json`; `gateway.json` is shared with the Rust side. Unit tests `src/test/kotlin/fleet/<area>/`, Compose tests `src/androidTest/kotlin/fleet/<area>/`.

## Shared API (A1 creates it first; the others code against these signatures)

```kotlin
package fleet.kit
object Semio { val colors: Colors @Composable get; val type: Type @Composable get; val space: Space }
class Colors(val base, val panel, val foreground, val muted, val mutedForeground, val accent, val accentForeground, val border, val borderEmphasized, val secondary, val tertiary, val danger, val warning, val success, val info: Color, val presence: List<Color>) { fun surface(level: Int): Color }
class Type(val label: TextStyle /*mono 11sp*/, val body: TextStyle /*mono 13sp*/, val title: TextStyle /*sans 16sp*/, val figure: TextStyle /*sans 22sp*/)
object Space { val xs = 4.dp; val s = 6.dp; val m = 10.dp; val l = 16.dp; val touch = 44.dp; val line = 1.dp }
enum class Tone { Neutral, Good, Active, Notice, Bad, Muted }
@Composable fun Text(text: String, modifier: Modifier = Modifier, style: TextStyle = Semio.type.body, color: Color = Color.Unspecified, maxLines: Int = Int.MAX_VALUE)
@Composable fun Section(title: String, modifier: Modifier = Modifier, count: Int? = null, trailing: @Composable RowScope.() -> Unit = {}, content: @Composable ColumnScope.() -> Unit)
@Composable fun Row2(title: String, modifier: Modifier = Modifier, detail: String? = null, tone: Tone? = null, badge: String? = null, selected: Boolean = false, onClick: (() -> Unit)? = null, trailing: @Composable RowScope.() -> Unit = {})
@Composable fun Badge(text: String, tone: Tone = Tone.Neutral)
@Composable fun Figure(label: String, value: String, modifier: Modifier = Modifier, tone: Tone = Tone.Neutral, fraction: Float? = null)
@Composable fun Figures(items: List<FigureItem>, columns: Int = 3)           // joined cells, 1 dp dividers
@Composable fun Action(text: String, modifier: Modifier = Modifier, tone: Tone = Tone.Neutral, primary: Boolean = false, enabled: Boolean = true, onClick: () -> Unit)
@Composable fun Actions(modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit) // joined row
@Composable fun Glyph(icon: Icon, description: String, onClick: () -> Unit, enabled: Boolean = true) // 44 dp target, own vector icons
@Composable fun <T> Choice(options: List<T>, selected: T, label: (T) -> String, onSelect: (T) -> Unit, modifier: Modifier = Modifier) // joined segmented, scrolls
@Composable fun <T> Picker(title: String, options: List<T>, selected: T?, label: (T) -> String, onSelect: (T) -> Unit)               // opens a sheet, searchable over 12
@Composable fun Toggle(text: String, checked: Boolean, onChange: (Boolean) -> Unit)
@Composable fun Field(value: String, onChange: (String) -> Unit, label: String, modifier: Modifier = Modifier, placeholder: String = "", lines: IntRange = 1..1, secret: Boolean = false, error: String? = null, keyboard: KeyboardOptions = KeyboardOptions.Default)
@Composable fun Search(value: String, onChange: (String) -> Unit, placeholder: String)
@Composable fun Sheet(onDismiss: () -> Unit, title: String, content: @Composable ColumnScope.() -> Unit)
@Composable fun Confirm(title: String, text: String, action: String, onConfirm: () -> Unit, onDismiss: () -> Unit, tone: Tone = Tone.Bad, typed: String? = null) // typed: exact text required
@Composable fun Fields(items: List<Pair<String, String?>>)                      // key/value table, long-press copies
@Composable fun Notice(text: String, tone: Tone = Tone.Notice, action: String? = null, onAction: () -> Unit = {})
@Composable fun Empty(text: String)
@Composable fun Progress(text: String, fraction: Float? = null, onCancel: (() -> Unit)? = null)
@Composable fun <T> TreeRows(...)  // A1 chooses; indent 12 dp with guide lines, fold glyph, depth from the item
@Composable fun Plot(series: List<Series>, range: LongRange, bounds: ClosedFloatingPointRange<Double>, unit: String, modifier: Modifier = Modifier, gapMs: Long = 125_000)
class Series(val name: String, val color: Color, val dash: FloatArray?, val points: List<Pair<Long, Double?>>)
@Composable fun GraphCanvas(size: DpSize, modifier: Modifier = Modifier, onTap: (Offset) -> Unit, draw: DrawScope.(scale: Float) -> Unit) // pan, pinch, fit, double tap
@Composable fun ago(atMs: Long?): String;  @Composable fun span(ms: Long?): String;  fun bytes(value: Long): String;  @Composable fun clock(atMs: Long): String

package fleet.wire
class Failure(val status: Int, val code: String?, message: String, val unknownOutcome: Boolean, val body: JsonObject?) : IOException(message)
val Wire: Json  // ignoreUnknownKeys, explicitNulls = false, coerceInputValues
class Api(connection: Connection, node: String? = null) {   // bound to one machine; session.api(node), session.api = the chosen one; '?' in a path throws
  suspend fun <T> get(path: String, serializer: KSerializer<T>, vararg query: Pair<String, String?>): T
  suspend fun <B, T> post(path: String, body: B, bodySerializer: KSerializer<B>, serializer: KSerializer<T>): T
  fun lines(path: String, vararg query: Pair<String, String?>): Flow<JsonObject> // cold; cancellation closes the socket
}
package fleet.app
class Session : ViewModel() {            // one per connected console, survives rotation
  val api: Api; val role: Role; val node: StateFlow<String?>; val language: Language
  val online: StateFlow<Link>            // Live, Waiting(since), Refused(message)
  val state: StateFlow<FleetState?>      // /api/state?at=, polled while visible (5 s), type owned by A2 in fleet/State.kt
  fun act(label: String, key: String = label, block: suspend () -> Unit): Boolean // false while key is in flight (busy(key)); reports queue, failures stay until dismissed
  // view models live per destination; state shared between destinations uses viewModel(sessionOwner()); confirmations name the machine with aimed(text, node) and are kept in remember(node)
  fun open(destination: Destination); fun back()
}
val LocalSession: ProvidableCompositionLocal<Session>
sealed interface Destination             // A1 owns the file; every screen is a data object/class listed below
```

Destinations: `Tasks, Task(id), Launcher, Command(id, preset: Map<String,String>)`; `Overview, Machines, Machine(id), Topology, History, Accounts, Events, Snapshot`; `Code(section, focus: String?)`; `Tickets(goal: String?), Ticket(id), Goals, Claims, Agents, Blockers`; `Files(path), Document(path, recovery), FileHistory`; `Settings, Preferences, Keys, Diagnostics`. Screen entry points are `@Composable fun <Name>Screen(...)` in the owner's folder with the destination's fields as parameters.

## Navigation

Phone: bottom bar with five joined cells: Fleet, Tasks, Work, Code, Files; the connection/search/settings live in the 44 dp top bar (current machine picker = `node`, link state). Each area has a scrolling joined section strip under the top bar. Landscape and ≥ 600 dp: rail instead of the bottom bar; ≥ 840 dp: list and detail side by side. Predictive back. State of every area survives switching and process death (`rememberSaveable`).

## Look

Semio, not Material: sharp corners, no shadow or elevation, surfaces touch, one shared 1 dp border between neighbours (never two, no gaps, no floating cards), Anta for titles and figures, Share Tech Mono for everything else, primary #ff344f only for the active thing and faults, status as a 7 dp square plus a word (never colour alone). Dense but every target ≥ 44 dp. Edge-to-edge with correct insets, IME aware. Light, dark, system. Numbers right-aligned and tabular. Loading shows content that is already known; no full-screen spinners after the first load. Icons are own vector paths on a 24 grid, 1.5 stroke, square caps.

## Behaviour

- Language is asked on first start (English, Deutsch); no default, no fallback to the device language. Uses the app's own localized context.
- Connect: address, token, optional name; several saved consoles; tokens encrypted with an Android Keystore AES-GCM key, no backup. HTTPS required; `http://` only for loopback (`127.0.0.1`, `localhost`, `10.0.2.2` in debug builds only) through a network security config. An unknown certificate shows its SHA-256 fingerprint and is pinned per console only after confirmation; a changed fingerprint blocks with a clear explanation.
- Live data comes from the NDJSON streams while the screen is started; reconnect with backoff 0.5 s → 15 s; stale content stays visible with its age.
- Everything mutating is confirmed when destructive or marked `mutating`; an unknown outcome is said so and never retried by the app.
- TalkBack: headings, state descriptions, live region for the notice line, canvas graphs have a list alternative. Font scale 200 % must work. Reduced motion respected.
- Viewers (403) see the read-only fleet and codebase and a plain explanation elsewhere.

Failures: models keep the `Throwable`/`Failure`, screens write `Notice(describe(it), Tone.Bad, detail = detail(it))` (`app/Describe.kt`), so the text follows the chosen language; numbers are formatted with `currentLocale()`, counts use `<plurals>`. Words: `android-glossary.md`.
