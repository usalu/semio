using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace Semio.WorkerStatus
{
    internal sealed partial class Tray
    {
        const string StorageScript = @"💽️storage\🟨️.mjs";
        static readonly Regex TargetId = new Regex("^[a-z0-9][a-z0-9-]{0,63}$");
        CancellationTokenSource storageRun;

        sealed class StorageTarget
        {
            internal string Id, Label, Description;
            public override string ToString() { return Label; }
        }

        string Localized(object value)
        {
            var text = value as Dictionary<string, object>;
            return text == null ? "" : ActivityReader.Text(text, de ? "de" : "en");
        }

        static Dictionary<string, object> RunStorage(string worktree, string mesh, string verb, string target, CancellationToken cancellation, int timeoutMs, Action<Dictionary<string, object>> onRow)
        {
            Dictionary<string, object> last = null;
            var arguments = verb + " \"" + worktree + "\"" + (target == null ? "" : " " + target);
            var code = RunRuntime(worktree, mesh, StorageScript, arguments, cancellation, timeoutMs, line =>
            {
                Dictionary<string, object> row = null;
                try { row = ActivityReader.Parse(line); } catch (ArgumentException) { } catch (InvalidOperationException) { }
                if (row == null) return;
                last = row;
                if (onRow != null) onRow(row);
            });
            if (code != 0 || last == null) throw new IOException("Storage " + verb + " failed.");
            return last;
        }

        static bool PluginIdValid(string id)
        {
            if (string.IsNullOrEmpty(id) || id.Length > 128 || id == "." || id == ".." || id.StartsWith("-") || id.Contains("..")) return false;
            return id.All(c => !char.IsControl(c) && !char.IsWhiteSpace(c) && "\\/:\"'`$%^&|<>;*?".IndexOf(c) < 0);
        }

        string KindText(string kind)
        {
            return kind == "cache" ? L("Cache", "Cache") : kind == "source" ? L("Source", "Quelle") : kind == "state" ? L("State", "Zustand") : kind;
        }

        void ShowStorage(ListView list, ListView plugins, ComboBox targets, Dictionary<string, object> snapshot, Label status)
        {
            var storage = Child(snapshot, "storage") ?? new Dictionary<string, object>();
            list.BeginUpdate();
            try
            {
                list.Items.Clear();
                foreach (var category in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(storage, "categories")))
                    list.Items.Add(new ListViewItem(new[] { Localized(ActivityReader.Get(category, "label")), KindText(ActivityReader.Text(category, "kind")),
                        FormatBytes(Bytes(category, "bytes")), (ActivityReader.OptionalNumber(category, "files") ?? 0).ToString("N0", CultureInfo.CurrentCulture),
                        ActivityReader.Get(category, "clearable") as string ?? L("Not clearable", "Nicht löschbar") }));
            }
            finally { list.EndUpdate(); }
            plugins.BeginUpdate();
            try
            {
                plugins.Items.Clear();
                foreach (var plugin in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(storage, "plugins")).OrderByDescending(row => ActivityReader.Number(row, "bytes")))
                {
                    var id = ActivityReader.Text(plugin, "id");
                    var used = ActivityReader.OptionalNumber(plugin, "lastUsedMs");
                    plugins.Items.Add(new ListViewItem(new[] { id, FormatBytes(Bytes(plugin, "bytes")), FormatBytes(Bytes(plugin, "exclusiveDependencyBytes")),
                        used.HasValue ? Age(used.Value) : L("Never", "Nie"),
                        Equals(ActivityReader.Get(plugin, "held"), true) ? L("in use", "in Benutzung") : Equals(ActivityReader.Get(plugin, "unused"), true) ? L("yes", "ja") : L("no", "nein") }) { Tag = id });
                }
            }
            finally { plugins.EndUpdate(); }
            var selected = targets.SelectedItem as StorageTarget;
            targets.Items.Clear();
            foreach (var target in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(snapshot, "targets")))
            {
                var id = ActivityReader.Text(target, "id");
                if (!TargetId.IsMatch(id)) continue;
                var item = new StorageTarget { Id = id, Label = Localized(ActivityReader.Get(target, "label")), Description = Localized(ActivityReader.Get(target, "description")) };
                targets.Items.Add(item);
                if (selected != null && selected.Id == id) targets.SelectedItem = item;
            }
            if (targets.SelectedIndex < 0 && targets.Items.Count > 0) targets.SelectedIndex = 0;
            status.Text = L("Total ", "Gesamt ") + FormatBytes(Bytes(storage, "totalBytes")) + " · " + L("cache ", "Cache ") + FormatBytes(Bytes(storage, "cacheBytes")) +
                " · " + L("source ", "Quelle ") + FormatBytes(Bytes(storage, "sourceBytes")) + " · " + L("state ", "Zustand ") + FormatBytes(Bytes(storage, "stateBytes")) +
                (Equals(ActivityReader.Get(storage, "partial"), true) ? " · " + L("partial", "teilweise") : "");
        }

        void AddStorage(TabControl tabs, string worktree)
        {
            var tab = new TabPage(L("Storage", "Speicher"));
            var list = new ListView { Dock = DockStyle.Fill, View = View.Details, FullRowSelect = true, GridLines = true, AccessibleName = tab.Text };
            var plugins = new ListView { Dock = DockStyle.Fill, View = View.Details, FullRowSelect = true, GridLines = true, MultiSelect = false, AccessibleName = L("Plugin caches", "Plugin-Caches") };
            plugins.Columns.Add(L("Plugin", "Plugin"), 200);
            plugins.Columns.Add(L("Caches", "Caches"), 90);
            plugins.Columns.Add(L("Own packages", "Eigene Pakete"), 110);
            plugins.Columns.Add(L("Last used", "Zuletzt benutzt"), 100);
            plugins.Columns.Add(L("Unused", "Ungenutzt"), 90);
            var split = new SplitContainer { Dock = DockStyle.Fill, Orientation = Orientation.Horizontal };
            var pluginBar = new FlowLayoutPanel { Dock = DockStyle.Top, AutoSize = true, Padding = new Padding(6) };
            var pluginTitle = new Label { AutoSize = true, Padding = new Padding(0, 6, 0, 0), Text = L("Plugin caches", "Plugin-Caches") };
            var clearPlugin = new Button { AutoSize = true, Text = L("Clear selected plugin…", "Ausgewähltes Plugin löschen…"), Enabled = false, AccessibleName = L("Clear selected plugin caches", "Caches des ausgewählten Plugins löschen") };
            pluginBar.Controls.Add(pluginTitle);
            pluginBar.Controls.Add(clearPlugin);
            split.Panel1.Controls.Add(list);
            split.Panel2.Controls.Add(plugins);
            split.Panel2.Controls.Add(pluginBar);
            list.Columns.Add(L("Category", "Kategorie"), 220);
            list.Columns.Add(L("Kind", "Art"), 80);
            list.Columns.Add(L("Size", "Größe"), 100);
            list.Columns.Add(L("Files", "Dateien"), 90);
            list.Columns.Add(L("Cleared by", "Gelöscht durch"), 140);
            var bar = new FlowLayoutPanel { Dock = DockStyle.Top, AutoSize = true, Padding = new Padding(6) };
            var refresh = new Button { AutoSize = true, Text = L("Refresh", "Aktualisieren"), AccessibleName = L("Refresh storage", "Speicher aktualisieren") };
            var targets = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = 200, AccessibleName = L("Clear target", "Löschziel") };
            var preview = new Button { AutoSize = true, Text = L("Preview", "Vorschau"), Enabled = false, AccessibleName = L("Preview clearing", "Löschvorschau") };
            var clear = new Button { AutoSize = true, Text = L("Clear…", "Löschen…"), Enabled = false, AccessibleName = L("Clear selected target", "Ausgewähltes Ziel löschen") };
            var cancel = new Button { AutoSize = true, Text = L("Cancel", "Abbrechen"), Enabled = false, AccessibleName = L("Cancel storage operation", "Speichervorgang abbrechen") };
            var status = new Label { AutoSize = true, Padding = new Padding(4, 6, 0, 0), AccessibleName = L("Storage status", "Speicherstatus") };
            foreach (Control control in new Control[] { refresh, targets, preview, clear, cancel, status }) bar.Controls.Add(control);
            tab.Controls.Add(split);
            tab.Controls.Add(bar);
            tabs.TabPages.Add(tab);
            bool loaded = false;
            Action<bool> busy = working =>
            {
                refresh.Enabled = !working;
                targets.Enabled = !working;
                preview.Enabled = !working && targets.Items.Count > 0;
                clear.Enabled = preview.Enabled;
                clearPlugin.Enabled = !working && plugins.SelectedItems.Count > 0;
                cancel.Enabled = working;
            };
            Func<Task> read = async () =>
            {
                if (storageRun != null) return;
                var lifetime = new CancellationTokenSource();
                storageRun = lifetime;
                busy(true);
                status.Text = L("Measuring storage…", "Speicher wird gemessen…");
                try
                {
                    var snapshot = await Task.Run(() => RunStorage(worktree, mesh, "storage", null, lifetime.Token, 120000, null));
                    if (quitting) return;
                    loaded = true;
                    ShowStorage(list, plugins, targets, snapshot, status);
                }
                catch (OperationCanceledException) { if (!quitting) status.Text = L("Cancelled", "Abgebrochen"); }
                catch (Exception)
                {
                    if (!quitting) status.Text = L("Storage unavailable. Previous view retained.", "Speicher nicht verfügbar. Vorherige Ansicht beibehalten.");
                }
                finally
                {
                    storageRun = null;
                    lifetime.Dispose();
                    if (!quitting) busy(false);
                }
            };
            Func<string, Task<long?>> plan = async argument =>
            {
                var lifetime = new CancellationTokenSource();
                storageRun = lifetime;
                busy(true);
                status.Text = L("Planning…", "Wird geplant…");
                try
                {
                    var result = await Task.Run(() => RunStorage(worktree, mesh, "plan", argument, lifetime.Token, 120000, null));
                    return quitting ? null : ActivityReader.OptionalNumber(result, "bytes");
                }
                catch (OperationCanceledException) { if (!quitting) status.Text = L("Cancelled", "Abgebrochen"); }
                catch (Exception) { if (!quitting) status.Text = L("Plan unavailable.", "Plan nicht verfügbar."); }
                finally
                {
                    storageRun = null;
                    lifetime.Dispose();
                    if (!quitting) busy(false);
                }
                return null;
            };
            refresh.Click += async (sender, args) => await read();
            preview.Click += async (sender, args) =>
            {
                var target = targets.SelectedItem as StorageTarget;
                if (target == null || storageRun != null) return;
                var bytes = await plan(target.Id);
                if (!quitting && bytes.HasValue) status.Text = target.Label + " · " + L("would free ", "würde freigeben ") + FormatBytes(bytes);
            };
            Func<string, string, string, Task> clearFlow = async (argument, title, tail) =>
            {
                if (storageRun != null) return;
                var bytes = await plan(argument);
                if (quitting || !bytes.HasValue) return;
                var answer = MessageBox.Show(window, title + Environment.NewLine + Environment.NewLine + L("Clearing frees about ", "Löschen gibt etwa ") + FormatBytes(bytes) + tail,
                    L("Clear storage", "Speicher löschen"), MessageBoxButtons.YesNo, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button2);
                if (answer != DialogResult.Yes) { status.Text = L("Cancelled", "Abgebrochen"); return; }
                var lifetime = new CancellationTokenSource();
                storageRun = lifetime;
                busy(true);
                var progress = new Progress<string>(message => { if (!quitting) status.Text = message; });
                long? freed = null;
                try
                {
                    status.Text = L("Clearing…", "Wird gelöscht…");
                    await Task.Run(() => RunStorage(worktree, mesh, "clear", argument, lifetime.Token, 0, row =>
                    {
                        var phase = ActivityReader.Text(row, "phase");
                        if (phase == "progress") ((IProgress<string>)progress).Report(ActivityReader.Text(row, "message"));
                        else if (phase == "done") freed = ActivityReader.OptionalNumber(row, "freedBytes");
                    }));
                    if (!quitting) status.Text = L("Freed ", "Freigegeben ") + FormatBytes(freed);
                }
                catch (OperationCanceledException) { if (!quitting) status.Text = L("Cancelled", "Abgebrochen"); }
                catch (Exception) { if (!quitting) status.Text = L("Clearing failed.", "Löschen fehlgeschlagen."); }
                finally
                {
                    storageRun = null;
                    lifetime.Dispose();
                    if (!quitting) busy(false);
                }
                if (!quitting) await read();
            };
            clear.Click += async (sender, args) =>
            {
                var target = targets.SelectedItem as StorageTarget;
                if (target != null) await clearFlow(target.Id, target.Label + Environment.NewLine + target.Description, L(". This cannot be undone. Continue?", " frei. Das kann nicht rückgängig gemacht werden. Fortfahren?"));
            };
            plugins.SelectedIndexChanged += (sender, args) => clearPlugin.Enabled = storageRun == null && plugins.SelectedItems.Count > 0;
            clearPlugin.Click += async (sender, args) =>
            {
                if (plugins.SelectedItems.Count == 0) return;
                var id = plugins.SelectedItems[0].Tag as string;
                if (!PluginIdValid(id)) { status.Text = L("Invalid plugin name.", "Ungültiger Plugin-Name."); return; }
                await clearFlow("plugin-outputs \"" + id + "\"", L("Plugin caches of ", "Plugin-Caches von ") + id,
                    L(". Its packages stay; held, leased and open files are kept. Continue?", " frei. Seine Pakete bleiben erhalten; gehaltene, geleaste und geöffnete Dateien bleiben bestehen. Fortfahren?"));
            };
            cancel.Click += (sender, args) => { var current = storageRun; if (current != null) current.Cancel(); };
            tabs.SelectedIndexChanged += async (sender, args) => { if (tabs.SelectedTab == tab && !loaded) await read(); };
        }
    }
}
