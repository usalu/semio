using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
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
        const string StatusFolder = @"🧰️framework\🛍️products\🦑️repo\🔨️modules\🤝️shared-worktree\👷️worker-status\";
        readonly ToolStripLabel machinesMenu = new ToolStripLabel();
        CancellationTokenSource machinesRead, machinesPoll;
        System.Windows.Forms.Timer machinesTimer;
        bool polling;

        internal static string FormatBytes(long? bytes)
        {
            if (!bytes.HasValue) return "?";
            string[] units = { "B", "KB", "MB", "GB", "TB" };
            double value = bytes.Value;
            int unit = 0;
            while (value >= 1024 && unit < units.Length - 1) { value /= 1024; unit++; }
            return unit == 0 ? bytes.Value + " B" : value.ToString("0.0", CultureInfo.CurrentCulture) + " " + units[unit];
        }

        static double? Dbl(object value)
        {
            return value is int || value is long || value is decimal || value is double ? (double?)Convert.ToDouble(value, CultureInfo.InvariantCulture) : null;
        }

        static long? Bytes(Dictionary<string, object> row, string key) { return row == null ? null : ActivityReader.OptionalNumber(row, key); }

        static Dictionary<string, object> Child(Dictionary<string, object> row, string key)
        {
            return row == null ? null : ActivityReader.Get(row, key) as Dictionary<string, object>;
        }

        internal static int RunRuntime(string worktree, string mesh, string script, string arguments, CancellationToken cancellation, int timeoutMs, Action<string> onLine)
        {
            var runtime = File.ReadAllText(Path.Combine(mesh, "runtime")).Trim();
            var start = new ProcessStartInfo(runtime, "\"" + Path.Combine(worktree, StatusFolder + script) + "\" " + arguments) {
                WorkingDirectory = worktree, UseShellExecute = false, CreateNoWindow = true,
                RedirectStandardOutput = true, StandardOutputEncoding = Encoding.UTF8
            };
            using (var process = new Process { StartInfo = start })
            {
                process.OutputDataReceived += (sender, args) => { if (args.Data != null) onLine(args.Data); };
                process.Start();
                process.BeginOutputReadLine();
                var clock = Stopwatch.StartNew();
                while (!process.WaitForExit(100))
                {
                    if (!cancellation.IsCancellationRequested && (timeoutMs <= 0 || clock.ElapsedMilliseconds < timeoutMs)) continue;
                    KillTree(process);
                    cancellation.ThrowIfCancellationRequested();
                    throw new TimeoutException();
                }
                process.WaitForExit();
                cancellation.ThrowIfCancellationRequested();
                return process.ExitCode;
            }
        }

        static void KillTree(Process process)
        {
            try
            {
                var kill = new ProcessStartInfo("taskkill", "/PID " + process.Id + " /T /F") { UseShellExecute = false, CreateNoWindow = true };
                using (var killer = Process.Start(kill)) killer.WaitForExit(5000);
            }
            catch (Exception) { }
            try { process.Kill(); } catch (Exception) { }
        }

        internal static Dictionary<string, object> ReadMachines(string worktree, string mesh, CancellationToken cancellation)
        {
            var machine = ActivityReader.Read(Path.Combine(worktree, ".cache", "f", "machine.json"));
            var root = ActivityReader.Text(machine, "storeRoot");
            if (root.Length == 0) throw new IOException("No store root.");
            var output = new StringBuilder();
            var code = RunRuntime(worktree, mesh, "🟨️machines.mjs", "\"" + root + "\"", cancellation, 20000, line => { lock (output) output.Append(line); });
            if (code != 0) throw new IOException("Machines reader failed.");
            string text;
            lock (output) text = output.ToString();
            var snapshot = ActivityReader.Parse(text);
            if (snapshot == null || ActivityReader.Number(snapshot, "version") != 1) throw new IOException("Invalid machines.");
            return snapshot;
        }

        string Age(long at)
        {
            var seconds = Math.Max(0, (DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() - at) / 1000);
            return seconds < 90 ? seconds + " s" : seconds < 5400 ? (seconds / 60) + " min" : (seconds / 3600) + " h";
        }

        string PowerText(Dictionary<string, object> power)
        {
            if (power == null) return L("No outlet", "Keine Steckdose");
            var watts = Dbl(ActivityReader.Get(power, "watts"));
            if (ActivityReader.Get(power, "on") is bool && !(bool)ActivityReader.Get(power, "on")) return L("Off", "Aus");
            return watts.HasValue ? watts.Value.ToString("0.0", CultureInfo.CurrentCulture) + " W" : L("Unknown", "Unbekannt");
        }

        string CpuText(Dictionary<string, object> cpu)
        {
            if (cpu == null) return L("Unknown", "Unbekannt");
            var busy = Dbl(ActivityReader.Get(cpu, "busy"));
            var load = Dbl(ActivityReader.Get(cpu, "load"));
            return (busy.HasValue ? (busy.Value * 100).ToString("0", CultureInfo.CurrentCulture) + " %" : "?") +
                " · " + (load.HasValue ? load.Value.ToString("0.00", CultureInfo.CurrentCulture) : "?");
        }

        string MemoryText(Dictionary<string, object> memory, bool pressure)
        {
            if (memory == null) return L("Unknown", "Unbekannt");
            var text = FormatBytes(Bytes(memory, "usedBytes")) + "/" + FormatBytes(Bytes(memory, "totalBytes"));
            var level = ActivityReader.Get(memory, "pressure");
            return pressure && level != null ? text + " · " + Convert.ToString(level, CultureInfo.InvariantCulture) : text;
        }

        static string Joined(Dictionary<string, object> row, string key)
        {
            return row == null ? "" : string.Join(", ", ArrayOf<string>(ActivityReader.Get(row, key)));
        }

        string IssueText(Dictionary<string, object> issue)
        {
            return ActivityReader.Text(issue, L("en", "de"));
        }

        string HostName(Dictionary<string, object> machine)
        {
            var names = Child(Child(machine, "identity"), "names");
            foreach (var key in new[] { "local", "computer", "host" })
            {
                var name = names == null ? "" : ActivityReader.Text(names, key);
                if (name.Length > 0) return name;
            }
            var seen = ActivityReader.Text(machine, "host");
            return seen.Length > 0 ? seen : "–";
        }

        string MachineDetail(Dictionary<string, object> machine)
        {
            var identity = Child(machine, "identity");
            var names = Child(identity, "names");
            Func<string, string> name = key => names == null || ActivityReader.Text(names, key).Length == 0 ? "–" : ActivityReader.Text(names, key);
            var lines = new List<string> {
                ActivityReader.Text(machine, "fleetName"),
                L("Computer name", "Computername") + ": " + name("computer"),
                L("Local host name", "Lokaler Hostname") + ": " + name("local"),
                L("Host name", "Hostname") + ": " + name("host"),
                "IP: " + Joined(identity, "ipv4") + (Joined(identity, "ipv6").Length > 0 ? ", " + Joined(identity, "ipv6") : ""),
                "MAC: " + Joined(identity, "macs"),
                L("Model", "Modell") + ": " + (identity == null || ActivityReader.Text(identity, "model").Length == 0 ? "–" : ActivityReader.Text(identity, "model")),
                "RustDesk: " + RustdeskId(machine)
            };
            foreach (var issue in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(machine, "issues")))
            {
                lines.Add("⚠ " + IssueText(issue));
                var fix = ActivityReader.Text(issue, "fix");
                if (fix.Length > 0) lines.Add("   → " + fix);
            }
            return string.Join(Environment.NewLine, lines);
        }

        static string RustdeskId(Dictionary<string, object> machine)
        {
            var identity = Child(machine, "identity");
            var id = identity == null ? "" : ActivityReader.Text(identity, "rustdeskId");
            return id.Length > 0 ? id : "–";
        }

        string[] MachineRow(Dictionary<string, object> machine)
        {
            var power = Child(machine, "power");
            var cpu = Child(machine, "cpu");
            var memory = Child(machine, "memory");
            var disk = Child(machine, "disk");
            var storage = Child(machine, "storage");
            long at = new[] { power, cpu, memory, disk, storage }.Where(fact => fact != null).Select(fact => ActivityReader.Number(fact, "atMs")).DefaultIfEmpty(0).Max();
            var label = power == null ? null : ActivityReader.Get(power, "label") as string;
            var issues = ArrayOf<Dictionary<string, object>>(ActivityReader.Get(machine, "issues")).Count();
            return new[] {
                (Equals(ActivityReader.Get(machine, "fresh"), true) ? "" : "⚠ ") + ActivityReader.Text(machine, "fleetName"),
                HostName(machine),
                Joined(Child(machine, "identity"), "ipv4").Length > 0 ? Joined(Child(machine, "identity"), "ipv4") : "–",
                RustdeskId(machine),
                (issues > 0 ? "⚠ " : "") + issues,
                label ?? "", PowerText(power), CpuText(cpu), MemoryText(memory, true),
                disk == null ? L("Unknown", "Unbekannt") : FormatBytes(Bytes(disk, "freeBytes")),
                storage == null ? L("Unknown", "Unbekannt") : FormatBytes(Bytes(storage, "totalBytes")) + " · " + FormatBytes(Bytes(storage, "cacheBytes")),
                at > 0 ? Age(at) : L("Unknown", "Unbekannt")
            };
        }

        void ShowMachines(ListView list, Dictionary<string, object> snapshot, Label status)
        {
            double watts = 0;
            int count = 0;
            list.BeginUpdate();
            try
            {
                list.Items.Clear();
                foreach (var machine in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(snapshot, "machines")))
                {
                    count++;
                    var measured = Dbl(ActivityReader.Get(Child(machine, "power") ?? new Dictionary<string, object>(), "watts"));
                    if (measured.HasValue) watts += measured.Value;
                    list.Items.Add(new ListViewItem(MachineRow(machine)) { ToolTipText = MachineDetail(machine), Tag = RustdeskId(machine) });
                }
                foreach (var outlet in ArrayOf<Dictionary<string, object>>(ActivityReader.Get(snapshot, "outlets")))
                {
                    if (ActivityReader.Get(outlet, "origin") != null) continue;
                    var measured = Dbl(ActivityReader.Get(outlet, "watts"));
                    if (measured.HasValue) watts += measured.Value;
                    var label = ActivityReader.Text(outlet, "label");
                    var at = ActivityReader.Number(outlet, "atMs");
                    list.Items.Add(new ListViewItem(new[] { L("Unbound outlet", "Nicht zugeordnete Steckdose"),
                        "", "", "", "",
                        label.Length > 0 ? label : ActivityReader.Text(outlet, "device") + "#" + ActivityReader.Number(outlet, "channel"),
                        PowerText(outlet), "", "", "", "", at > 0 ? Age(at) : L("Unknown", "Unbekannt") }));
                }
            }
            finally { list.EndUpdate(); }
            var observed = ActivityReader.Number(snapshot, "observedAtMs");
            status.Text = count + L(" machines", " Rechner") + " · " + watts.ToString("0.0", CultureInfo.CurrentCulture) + " W " + L("measured", "gemessen") +
                " · " + (observed > 0 ? DateTimeOffset.FromUnixTimeMilliseconds(observed).ToLocalTime().ToString("T") : L("Unknown", "Unbekannt")) +
                (Equals(ActivityReader.Get(snapshot, "partial"), true) ? " · " + L("partial", "teilweise") : "");
        }

        void ShowMachinesMenu(Dictionary<string, object> snapshot)
        {
            var mine = ArrayOf<Dictionary<string, object>>(ActivityReader.Get(snapshot, "machines"))
                .FirstOrDefault(machine => ActivityReader.Text(machine, "origin") == origin);
            if (mine == null) { machinesMenu.Text = L("This machine · No data", "Dieser Rechner · Keine Daten"); return; }
            machinesMenu.Text = L("This machine", "Dieser Rechner") + " · " + PowerText(Child(mine, "power")) + " · CPU " +
                CpuText(Child(mine, "cpu")).Split('·')[0].Trim() + " · " + MemoryText(Child(mine, "memory"), false);
        }

        void StartMachinesMenu(string worktree)
        {
            machinesMenu.Enabled = false;
            machinesMenu.Text = L("This machine · Checking…", "Dieser Rechner · Wird geprüft…");
            machinesTimer = new System.Windows.Forms.Timer { Interval = 60000 };
            EventHandler poll = async (sender, args) =>
            {
                if (polling || machinesRead != null || quitting) return;
                polling = true;
                machinesPoll = new CancellationTokenSource();
                try
                {
                    var snapshot = await Task.Run(() => ReadMachines(worktree, mesh, machinesPoll.Token));
                    if (!quitting) ShowMachinesMenu(snapshot);
                }
                catch (Exception) { }
                finally { polling = false; if (machinesPoll != null) { machinesPoll.Dispose(); machinesPoll = null; } }
            };
            machinesTimer.Tick += poll;
            machinesTimer.Start();
            poll(null, EventArgs.Empty);
        }

        void AddMachines(TabControl tabs, string worktree)
        {
            var tab = new TabPage(L("Machines", "Rechner"));
            var list = new ListView { Dock = DockStyle.Fill, View = View.Details, FullRowSelect = true, GridLines = true, AccessibleName = tab.Text, ShowItemToolTips = true };
            list.Columns.Add(L("Fleet name", "Fleet-Name"), 130);
            list.Columns.Add(L("Host name", "Hostname"), 180);
            list.Columns.Add("IP", 110);
            list.Columns.Add("RustDesk", 90);
            list.Columns.Add(L("Issues", "Probleme"), 70);
            list.Columns.Add(L("Outlet", "Steckdose"), 110);
            list.Columns.Add(L("Power", "Leistung"), 80);
            list.Columns.Add(L("CPU (busy · load)", "CPU (Last · Load)"), 110);
            list.Columns.Add(L("Memory", "Speicher"), 150);
            list.Columns.Add(L("Disk free", "Datenträger frei"), 95);
            list.Columns.Add(L("Repo storage · cache", "Repo-Speicher · Cache"), 150);
            list.Columns.Add(L("Observed", "Beobachtet"), 80);
            var bar = new FlowLayoutPanel { Dock = DockStyle.Top, AutoSize = true, Padding = new Padding(6) };
            var refresh = new Button { AutoSize = true, Text = L("Refresh", "Aktualisieren"), AccessibleName = L("Refresh machines", "Rechner aktualisieren") };
            var cancel = new Button { AutoSize = true, Text = L("Cancel", "Abbrechen"), Enabled = false, AccessibleName = L("Cancel machines read", "Rechnerabfrage abbrechen") };
            var status = new Label { AutoSize = true, Padding = new Padding(4, 6, 0, 0), AccessibleName = L("Machines status", "Rechnerstatus") };
            var copy = new Button { AutoSize = true, Text = L("Copy RustDesk ID", "RustDesk-ID kopieren"), Enabled = false, AccessibleName = L("Copy the RustDesk ID of the selected machine", "RustDesk-ID der ausgewählten Maschine kopieren") };
            Func<string> selectedId = () => list.SelectedItems.Count == 1 ? list.SelectedItems[0].Tag as string : null;
            list.SelectedIndexChanged += (sender, args) => { var id = selectedId(); copy.Enabled = !string.IsNullOrEmpty(id) && id != "–"; };
            copy.Click += (sender, args) => { var id = selectedId(); if (!string.IsNullOrEmpty(id) && id != "–") Clipboard.SetText(id); };
            list.DoubleClick += (sender, args) =>
            {
                var id = selectedId();
                if (string.IsNullOrEmpty(id) || id == "–") return;
                try { Process.Start(new ProcessStartInfo("rustdesk://" + id) { UseShellExecute = true }); } catch (Exception) { }
            };
            bar.Controls.Add(refresh);
            bar.Controls.Add(cancel);
            bar.Controls.Add(copy);
            bar.Controls.Add(status);
            tab.Controls.Add(list);
            tab.Controls.Add(bar);
            tabs.TabPages.Add(tab);
            bool loaded = false;
            EventHandler read = async (sender, args) =>
            {
                if (machinesRead != null) return;
                var lifetime = new CancellationTokenSource();
                machinesRead = lifetime;
                refresh.Enabled = false;
                cancel.Enabled = true;
                status.Text = L("Reading machines…", "Rechner werden gelesen…");
                try
                {
                    var snapshot = await Task.Run(() => ReadMachines(worktree, mesh, lifetime.Token));
                    if (quitting) return;
                    loaded = true;
                    ShowMachines(list, snapshot, status);
                    ShowMachinesMenu(snapshot);
                }
                catch (OperationCanceledException) { if (!quitting) status.Text = L("Cancelled", "Abgebrochen"); }
                catch (Exception)
                {
                    if (!quitting) status.Text = L("Machines unavailable. Previous view retained.", "Rechner nicht verfügbar. Vorherige Ansicht beibehalten.");
                }
                finally
                {
                    machinesRead = null;
                    lifetime.Dispose();
                    if (!quitting) { refresh.Enabled = true; cancel.Enabled = false; }
                }
            };
            refresh.Click += read;
            cancel.Click += (sender, args) => { var current = machinesRead; if (current != null) current.Cancel(); };
            tabs.SelectedIndexChanged += (sender, args) => { if (tabs.SelectedTab == tab && !loaded) read(sender, args); };
        }
    }
}
