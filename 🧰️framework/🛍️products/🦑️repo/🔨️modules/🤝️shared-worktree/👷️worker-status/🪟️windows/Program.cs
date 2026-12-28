using System;
using System.Collections;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace Semio.WorkerStatus
{
    internal static class Program
    {
        static readonly string Fleet = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "semio", "fleet");

        [STAThread]
        static int Main(string[] args)
        {
            if (args.Length != 2) return 2;
            if (args[0] == "--self-test")
            {
                try { return Test(args[1]); }
                catch (Exception error) { Console.Error.WriteLine(error.Message); return 1; }
            }
            if (args[0] == "--life")
            {
                try { return Life(args[1]); }
                catch (Exception error) { Console.Error.WriteLine(error.Message); return 1; }
            }
            if (args[0] == "--verify-topology")
            {
                try
                {
                    var snapshot = Tray.ReadTopology(args[1], Path.Combine(Fleet, "mesh"), CancellationToken.None);
                    Console.WriteLine("groups={0} workers={1} storeAvailable={2}",
                        ((ICollection)snapshot["groups"]).Count, ((ICollection)snapshot["workers"]).Count, snapshot["storeAvailable"]);
                    return 0;
                }
                catch (Exception error) { Console.Error.WriteLine(error.Message); return 1; }
            }
            if (args[0] == "--verify-machines")
            {
                try
                {
                    var snapshot = Tray.ReadMachines(args[1], Path.Combine(Fleet, "mesh"), CancellationToken.None);
                    Console.WriteLine("machines={0} outlets={1} partial={2}",
                        ((ICollection)snapshot["machines"]).Count, ((ICollection)snapshot["outlets"]).Count, snapshot["partial"].ToString().ToLowerInvariant());
                    return 0;
                }
                catch (Exception error) { Console.Error.WriteLine(error.Message); return 1; }
            }
            if (args[0] == "--verify-services")
            {
                var state = Services.FleetSsh();
                Console.WriteLine("fleetSsh=" + state);
                return state == "running" ? 0 : 1;
            }
            if (args[0] != "--status") return 2;
            bool primary;
            using (var mutex = new Mutex(true, @"Local\SemioWorkerStatus", out primary))
            {
                if (!primary) return 0;
                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                using (var tray = new Tray(args[1], Fleet)) Application.Run(tray);
                return 0;
            }
        }

        /// <summary>💓️ The sign of life of a new tray program started by the life task: writes the marker the installer waits for and ends.</summary>
        static int Life(string marker)
        {
            var next = marker + ".next";
            File.WriteAllText(next, "{\"version\":1,\"pid\":" + System.Diagnostics.Process.GetCurrentProcess().Id + ",\"atMs\":" + DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() + "}\n");
            if (File.Exists(marker)) File.Delete(marker);
            File.Move(next, marker);
            return 0;
        }

        static int Test(string fixture)
        {
            var data = ActivityReader.Parse(File.ReadAllText(fixture));
            var starts = ((IEnumerable)data["starts"]).Cast<Dictionary<string, object>>();
            var completed = ((IEnumerable)data["completed"]).Cast<Dictionary<string, object>>();
            var live = ((IEnumerable)data["livePids"]).Cast<object>().Select(Convert.ToInt64).ToArray();
            var rows = ActivityReader.Project(starts, completed, (pid, at) => live.Contains(pid));
            const string config = @"C:\ProgramData\ssh\semio-fleet.conf";
            return rows.Select(row => row.State).SequenceEqual(((IEnumerable)data["expected"]).Cast<string>()) &&
                Services.IsFleetSshImage("sshd.exe -f \"" + config + "\"", config) &&
                !Services.IsFleetSshImage("sshd.exe -f C:\\ProgramData\\ssh\\sshd_config", config) &&
                DashboardState.SelfTest(Path.Combine(Path.GetDirectoryName(Path.GetFullPath(fixture)), "🎛️dashboard", "🧪️dashboard.json")) ? 0 : 1;
        }
    }

    internal sealed partial class Tray : ApplicationContext
    {
        readonly NotifyIcon icon = new NotifyIcon();
        readonly Form window = new Form();
        readonly ListView history = new ListView();
        readonly TextBox details = new TextBox();
        readonly Label summary = new Label();
        readonly ToolStripLabel sshMenu = new ToolStripLabel();
        readonly ToolStripLabel replicaMenu = new ToolStripLabel();
        readonly ToolStripLabel buildMenu = new ToolStripLabel();
        readonly System.Windows.Forms.Timer timer = new System.Windows.Forms.Timer();
        readonly FileSystemWatcher changes;
        readonly ActivityJournal starts, completed;
        readonly string mesh, cache, origin;
        readonly bool de;
        bool refreshing, quitting;
        string rendered = "";

        string L(string en, string german) { return de ? german : en; }

        internal Tray(string worktree, string fleet)
        {
            var language = Environment.GetEnvironmentVariable("SEMIO_LANGUAGE") ?? Thread.CurrentThread.CurrentUICulture.TwoLetterISOLanguageName;
            if (language != "en" && language != "de") throw new InvalidOperationException("Set SEMIO_LANGUAGE to en or de.");
            de = language == "de";
            mesh = Path.Combine(fleet, "mesh");
            cache = Path.Combine(worktree, ".cache", "f");
            starts = new ActivityJournal(Path.Combine(mesh, "gate-starts.jsonl"));
            completed = new ActivityJournal(Path.Combine(mesh, "gate.jsonl"));
            origin = ActivityReader.Text(ActivityReader.Read(Path.Combine(mesh, "origin.json")), "originId");
            window.Text = L("Semio Worker Activity", "Semio-Workeraktivität");
            window.StartPosition = FormStartPosition.CenterScreen;
            window.ClientSize = new Size(740, 470);
            window.MinimumSize = new Size(475, 280);
            window.AutoScaleMode = AutoScaleMode.Dpi;
            window.FormClosing += (sender, args) => { if (!quitting) { args.Cancel = true; window.Hide(); } };
            summary.Dock = DockStyle.Top;
            summary.AutoSize = true;
            summary.Padding = new Padding(12);
            summary.AccessibleName = L("Worker status", "Workerstatus");
            history.AccessibleName = L("Commands requested by fleet peers", "Von Fleet-Peers angeforderte Befehle");
            history.Dock = DockStyle.Fill;
            history.View = View.Details;
            history.FullRowSelect = true;
            history.GridLines = true;
            history.Columns.Add(L("Local time", "Ortszeit"), 165);
            history.Columns.Add(L("Requesting machine", "Anfragender Rechner"), 130);
            history.Columns.Add(L("Command", "Befehl"), 140);
            history.Columns.Add(L("Status", "Status"), 105);
            history.Columns.Add(L("Duration", "Dauer"), 95);
            history.Columns.Add(L("Exit", "Exitcode"), 55);
            history.SelectedIndexChanged += ShowTranscript;
            details.Dock = DockStyle.Fill;
            details.Multiline = true;
            details.ReadOnly = true;
            details.ScrollBars = ScrollBars.Both;
            details.WordWrap = false;
            details.AccessibleName = L("Command transcript", "Befehlsprotokoll");
            details.Font = new Font(FontFamily.GenericMonospace, 9);
            var split = new SplitContainer { Dock = DockStyle.Fill, Orientation = Orientation.Horizontal };
            split.Panel1.Controls.Add(history);
            split.Panel2.Controls.Add(details);
            var tabs = new TabControl { Dock = DockStyle.Fill };
            var activity = new TabPage(L("Command history", "Befehlsverlauf"));
            activity.Controls.Add(split);
            tabs.TabPages.Add(activity);
            AddTopology(tabs, worktree);
            AddMachines(tabs, worktree);
            AddStorage(tabs, worktree);
            AddAccounts(tabs, worktree);
            window.Controls.Add(tabs);
            window.Controls.Add(summary);
            var menu = new ContextMenuStrip();
            menu.Items.Add(new ToolStripLabel("Semio · " + origin));
            sshMenu.Text = L("Fleet SSH · Checking…", "Fleet-SSH · Wird geprüft…");
            menu.Items.Add(sshMenu);
            menu.Items.Add(replicaMenu);
            menu.Items.Add(buildMenu);
            menu.Items.Add(machinesMenu);
            menu.Items.Add(new ToolStripSeparator());
            AddDashboard(menu, worktree);
            menu.Items.Add(L("Open activity", "Aktivität öffnen"), null, (sender, args) => Open());
            menu.Items.Add(L("Quit status icon", "Statussymbol beenden"), null, (sender, args) => ExitThread());
            menu.Opening += Refresh;
            icon.ContextMenuStrip = menu;
            icon.Icon = SystemIcons.Information;
            icon.Text = window.Text;
            icon.Visible = true;
            icon.DoubleClick += (sender, args) => Open();
            if (Directory.Exists(mesh))
            {
                var handle = window.Handle;
                changes = new FileSystemWatcher(mesh, "gate*.jsonl");
                changes.NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.Size | NotifyFilters.FileName;
                changes.SynchronizingObject = window;
                changes.Changed += Refresh;
                changes.Created += Refresh;
                changes.Renamed += Refresh;
                changes.EnableRaisingEvents = true;
            }
            timer.Interval = 5000;
            timer.Tick += Refresh;
            timer.Start();
            Refresh(null, EventArgs.Empty);
            StartMachinesMenu(worktree);
            StartAccountsPublisher(worktree);
        }

        void Open()
        {
            window.Show();
            window.WindowState = FormWindowState.Normal;
            window.Activate();
            history.Focus();
            Refresh(null, EventArgs.Empty);
        }

        string TranslateState(string value)
        {
            switch (value)
            {
                case "running": return L("Running", "Läuft");
                case "succeeded": return L("Succeeded", "Erfolgreich");
                case "failed": return L("Failed", "Fehlgeschlagen");
                case "refused": return L("Refused", "Abgelehnt");
                default: return L("Interrupted", "Unterbrochen");
            }
        }

        async void ShowTranscript(object sender, EventArgs args)
        {
            if (history.SelectedItems.Count == 0) { details.Clear(); return; }
            var row = (Activity)history.SelectedItems[0].Tag;
            var record = await Task.Run(() => ActivityReader.Transcript(mesh, row));
            if (quitting || history.SelectedItems.Count == 0 || !ReferenceEquals(row, history.SelectedItems[0].Tag)) return;
            if (record == null)
            {
                details.Text = L("No transcript is available for this entry.", "Für diesen Eintrag ist kein Protokoll verfügbar.");
                return;
            }
            var text = L("Command", "Befehl") + Environment.NewLine + ActivityReader.Text(record, "command") + Environment.NewLine +
                Environment.NewLine + "stdout" + Environment.NewLine + ActivityReader.Text(record, "stdout") +
                Environment.NewLine + "stderr" + Environment.NewLine + ActivityReader.Text(record, "stderr");
            details.Text = text.Replace("\r\n", "\n").Replace("\n", Environment.NewLine);
        }

        async void Refresh(object sender, EventArgs args)
        {
            if (refreshing) return;
            refreshing = true;
            try
            {
                bool show = window.Visible;
                var state = await Task.Run(() =>
                {
                    var beat = ActivityReader.Read(Path.Combine(cache, "boot", "beat.json"));
                    var agent = ActivityReader.Read(Path.Combine(cache, "sidecars", "build-agent.json"));
                    var now = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();
                    var replicaAt = ActivityReader.Number(beat, "wallMs");
                    var agentAt = ActivityReader.Number(agent, "wallMs");
                    bool replica = replicaAt > 0 && now - replicaAt < 20000;
                    bool build = agentAt > 0 && now - agentAt < 30000;
                    var activity = ActivityReader.Project(starts.Read(), completed.Read(), ActivityReader.Alive);
                    return new { Replica = replica, Build = build, Ssh = Services.FleetSsh(), Active = activity.Count(row => row.State == "running"),
                        Rows = show ? activity.Take(500).ToArray() : new Activity[0] };
                });
                if (quitting) return;
                var ssh = state.Ssh == "running" ? L("Running · TCP 22977", "Läuft · TCP 22977") :
                    state.Ssh == "stopped" ? L("Stopped", "Gestoppt") :
                    state.Ssh == "missing" ? L("Not configured", "Nicht konfiguriert") : L("Unknown", "Unbekannt");
                sshMenu.Text = L("Fleet SSH service", "Fleet-SSH-Dienst") + " · " + ssh;
                replicaMenu.Text = state.Replica ? L("Replica daemon · Running", "Replikatdienst · Läuft") : L("Replica daemon · Unavailable", "Replikatdienst · Nicht verfügbar");
                buildMenu.Text = state.Build ? L("Build agent · Running", "Build-Agent · Läuft") : L("Build agent · Unavailable", "Build-Agent · Nicht verfügbar");
                var label = origin + " · " + sshMenu.Text + " · " + replicaMenu.Text + " · " + buildMenu.Text;
                if (state.Active > 0) label += " · " + state.Active + L(" peer commands", " Peer-Befehle");
                if (summary.Text != label) summary.Text = label;
                var tooltip = L("Semio Worker", "Semio-Worker") + " · " + origin;
                if (icon.Text != tooltip) icon.Text = tooltip;
                icon.Icon = !state.Replica || !state.Build || state.Ssh != "running" ? SystemIcons.Warning : state.Active > 0 ? SystemIcons.Application : SystemIcons.Information;
                if (!show) return;
                var signature = string.Join("\n", state.Rows.Select(row => row.At + "|" + row.Peer + "|" + row.Verb + "|" + row.State));
                if (signature == rendered) return;
                rendered = signature;
                history.BeginUpdate();
                history.Items.Clear();
                foreach (var row in state.Rows)
                    history.Items.Add(new ListViewItem(new[] { DateTimeOffset.FromUnixTimeMilliseconds(row.At).LocalDateTime.ToString("g"),
                        row.Peer, row.Verb, TranslateState(row.State), row.DurationMs.HasValue ? row.DurationMs + " ms" : "",
                        row.ExitCode.HasValue ? row.ExitCode.ToString() : "" }) { Tag = row });
                history.EndUpdate();
            }
            finally { refreshing = false; }
        }

        protected override void ExitThreadCore()
        {
            quitting = true;
            if (topologyRead != null) topologyRead.Cancel();
            var machines = machinesRead; if (machines != null) machines.Cancel();
            var poll = machinesPoll; if (poll != null) poll.Cancel();
            var storage = storageRun; if (storage != null) storage.Cancel();
            if (machinesTimer != null) machinesTimer.Dispose();
            timer.Stop();
            timer.Dispose();
            if (changes != null) changes.Dispose();
            icon.Visible = false;
            icon.ContextMenuStrip.Dispose();
            icon.Dispose();
            window.Dispose();
            base.ExitThreadCore();
        }
    }
}
