using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace Semio.WorkerStatus
{
    internal sealed partial class Tray
    {
        CancellationTokenSource topologyRead;

        void AddTopology(TabControl tabs, string worktree)
        {
            var tab = new TabPage(L("Topology", "Topologie"));
            var tree = new TreeView { Dock = DockStyle.Fill, AccessibleName = tab.Text };
            var bar = new FlowLayoutPanel { Dock = DockStyle.Top, AutoSize = true, Padding = new Padding(6) };
            var refresh = new Button { AutoSize = true, Text = L("Refresh", "Aktualisieren") };
            var cancel = new Button { AutoSize = true, Text = L("Cancel", "Abbrechen"), Enabled = false };
            var status = new Label { AutoSize = true, Padding = new Padding(4, 6, 0, 0) };
            bar.Controls.Add(refresh);
            bar.Controls.Add(cancel);
            bar.Controls.Add(status);
            tab.Controls.Add(tree);
            tab.Controls.Add(bar);
            tabs.TabPages.Add(tab);
            bool loaded = false;
            EventHandler read = async (sender, args) =>
            {
                if (topologyRead != null) return;
                var lifetime = new CancellationTokenSource();
                topologyRead = lifetime;
                refresh.Enabled = false;
                cancel.Enabled = true;
                status.Text = L("Reading fleet observations…", "Fleet-Beobachtungen werden gelesen…");
                try
                {
                    var snapshot = await Task.Run(() => ReadTopology(worktree, mesh, lifetime.Token));
                    if (quitting) return;
                    bool available = Equals(ActivityReader.Get(snapshot, "storeAvailable"), true);
                    bool partial = Equals(ActivityReader.Get(snapshot, "partial"), true);
                    if (available || !loaded) ShowTopology(tree, snapshot);
                    if (available) loaded = true;
                    status.Text = !available
                        ? loaded ? L("Store unavailable. Showing previous observations.", "Speicher nicht verfügbar. Vorherige Beobachtungen werden angezeigt.")
                            : L("Store unavailable. Declared groups only.", "Speicher nicht verfügbar. Nur konfigurierte Gruppen.")
                        : partial ? L("Some store reads timed out. Showing available observations.", "Zeitüberschreitung beim Lesen. Verfügbare Beobachtungen werden angezeigt.")
                            : L("Observed from this worker’s store", "Aus dem Speicher dieses Workers beobachtet");
                }
                catch (OperationCanceledException) { if (!quitting) status.Text = L("Cancelled", "Abgebrochen"); }
                catch (Exception)
                {
                    if (!quitting) status.Text = L("Topology unavailable. Previous view retained.", "Topologie nicht verfügbar. Vorherige Ansicht beibehalten.");
                }
                finally
                {
                    topologyRead = null;
                    lifetime.Dispose();
                    if (!quitting) { refresh.Enabled = true; cancel.Enabled = false; }
                }
            };
            refresh.Click += read;
            cancel.Click += (sender, args) => { if (topologyRead != null) topologyRead.Cancel(); };
            tabs.SelectedIndexChanged += (sender, args) => { if (tabs.SelectedTab == tab && !loaded) read(sender, args); };
        }

        internal static Dictionary<string, object> ReadTopology(string worktree, string mesh, CancellationToken cancellation)
        {
            var runtime = File.ReadAllText(Path.Combine(mesh, "runtime")).Trim();
            var source = Path.Combine(worktree, @"🧰️framework\🛍️products\🦑️repo\🔨️modules\🤝️shared-worktree\👷️worker-status\🟨️topology.mjs");
            var start = new ProcessStartInfo(runtime, "\"" + source + "\" \"" + worktree + "\"") {
                WorkingDirectory = worktree, UseShellExecute = false, CreateNoWindow = true,
                RedirectStandardOutput = true, StandardOutputEncoding = Encoding.UTF8
            };
            using (var process = Process.Start(start))
            {
                var output = process.StandardOutput.ReadToEndAsync();
                var clock = Stopwatch.StartNew();
                while (!process.WaitForExit(100))
                {
                    if (!cancellation.IsCancellationRequested && clock.ElapsedMilliseconds < 15000) continue;
                    try { process.Kill(); } catch (InvalidOperationException) { }
                    cancellation.ThrowIfCancellationRequested();
                    throw new TimeoutException();
                }
                cancellation.ThrowIfCancellationRequested();
                if (process.ExitCode != 0) throw new IOException("Topology reader failed.");
                var snapshot = ActivityReader.Parse(output.GetAwaiter().GetResult());
                if (snapshot == null || ActivityReader.Number(snapshot, "version") != 1) throw new IOException("Invalid topology.");
                return snapshot;
            }
        }

        static IEnumerable<T> ArrayOf<T>(object value)
        {
            var rows = value as IEnumerable;
            return rows == null ? Enumerable.Empty<T>() : rows.OfType<T>();
        }

        string DisplayTime(Dictionary<string, object> row, string key)
        {
            var value = ActivityReader.Number(row, key);
            return value > 0 && value <= 253402300799999
                ? DateTimeOffset.FromUnixTimeMilliseconds(value).ToLocalTime().ToString("g")
                : L("Unknown", "Unbekannt");
        }

        void ShowTopology(TreeView tree, Dictionary<string, object> snapshot)
        {
            tree.BeginUpdate();
            try
            {
                tree.Nodes.Clear();
                var groups = tree.Nodes.Add(L("Declared groups", "Konfigurierte Gruppen"));
                foreach (var group in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(snapshot, "groups")))
                {
                    var node = groups.Nodes.Add(ActivityReader.Text(group, "id") + " · " + ActivityReader.Text(group, "storeProtocol"));
                    foreach (var key in new[] { "roles", "ports" })
                    {
                        var facts = ActivityReader.Get(group, key) as Dictionary<string, object>;
                        if (facts != null) foreach (var fact in facts) node.Nodes.Add(fact.Key + " · " + fact.Value);
                    }
                    var peers = ArrayOf<string>(ActivityReader.Get(group, "peerGroups"));
                    node.Nodes.Add(L("Peer groups", "Partnergruppen") + " · " + string.Join(", ", peers));
                }
                var workers = tree.Nodes.Add(L("Observed workers", "Beobachtete Worker") + " · " + ActivityReader.Text(snapshot, "group"));
                foreach (var worker in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(snapshot, "workers")))
                {
                    var state = ActivityReader.Text(worker, "workerState");
                    var node = workers.Nodes.Add(ActivityReader.Text(worker, "id") + " · " + ActivityReader.Text(worker, "platform") +
                        " · " + (state.Length == 0 ? L("Unknown", "Unbekannt") : state));
                    var addresses = ArrayOf<string>(ActivityReader.Get(worker, "addresses"));
                    var network = node.Nodes.Add(L("Addresses", "Adressen") + " · " + string.Join(", ", addresses));
                    foreach (var adapter in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(worker, "interfaces")))
                    {
                        var prefix = ActivityReader.OptionalNumber(adapter, "prefix");
                        network.Nodes.Add(ActivityReader.Text(adapter, "name") + " · " + ActivityReader.Text(adapter, "address") +
                            (prefix.HasValue ? "/" + prefix.Value : "") + " · " + ActivityReader.Text(adapter, "scope"));
                    }
                    node.Nodes.Add(L("Addresses observed", "Adressen beobachtet") + " · " + DisplayTime(worker, "addressObservedAtMs"));
                    var sshPort = ActivityReader.OptionalNumber(worker, "sshPort");
                    node.Nodes.Add("SSH · " + (sshPort.HasValue ? sshPort.Value.ToString() : L("Unknown port", "Unbekannter Port")) +
                        " · " + ActivityReader.Text(worker, "reach"));
                    node.Nodes.Add(L("Replica observed", "Replikat beobachtet") + " · " + DisplayTime(worker, "replicaAtMs"));
                    node.Nodes.Add(L("Worker stage", "Worker-Phase") + " · " + ActivityReader.Text(worker, "workerStage") + " · " + DisplayTime(worker, "workerAtMs"));
                }
                groups.Expand();
                workers.Expand();
            }
            finally { tree.EndUpdate(); }
        }
    }
}
