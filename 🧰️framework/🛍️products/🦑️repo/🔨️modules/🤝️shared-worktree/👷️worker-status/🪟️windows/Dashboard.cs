using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Web.Script.Serialization;
using System.Windows.Forms;

namespace Semio.WorkerStatus
{
    /// <summary>🧾️ What the menu shows of the events of `📜️script.ts dashboard &lt;verb&gt;` (`🧬️dashboard.json#/$defs/event`).</summary>
    internal sealed class DashboardState
    {
        internal string Phase = "", Address, Reason;
        internal bool Stoppable;

        internal void Apply(IDictionary<string, object> data, string language)
        {
            object state, value;
            if (!data.TryGetValue("state", out state)) return;
            switch (state as string)
            {
                case "starting": Phase = "starting"; Reason = null; break;
                case "running": Phase = "running"; Address = data.TryGetValue("url", out value) ? value as string : null; Stoppable = data.TryGetValue("stoppable", out value) && value is bool && (bool)value; Reason = null; break;
                case "opened": Phase = Address == null ? "" : "running"; Reason = null; break;
                case "stopped": Phase = ""; Address = null; Stoppable = false; Reason = null; break;
                case "failed":
                    Phase = "failed";
                    var error = data.TryGetValue("error", out value) ? value as IDictionary<string, object> : null;
                    Reason = error != null && error.TryGetValue(language, out value) ? value as string : null;
                    break;
            }
        }

        internal static bool SelfTest(string path)
        {
            var fixture = new JavaScriptSerializer().Deserialize<Dictionary<string, object>>(File.ReadAllText(path));
            var state = new DashboardState();
            var phases = ((System.Collections.IEnumerable)fixture["events"]).Cast<IDictionary<string, object>>().Select(data => { state.Apply(data, "en"); return state.Phase; }).ToArray();
            return phases.SequenceEqual(new[] { "starting", "running", "running", "", "failed" });
        }
    }

    internal sealed partial class Tray
    {
        readonly DashboardState dashboard = new DashboardState();
        ToolStripMenuItem dashboardStatus, dashboardStop;
        bool dashboardBusy;

        /// <summary>🎛️ The dashboard entries of the tray menu: web first, then the terminal.</summary>
        void AddDashboard(ContextMenuStrip menu, string worktree)
        {
            var web = Entry(L("Open &dashboard", "&Dashboard öffnen"), L("Open the repo dashboard in the browser", "Das Repo-Dashboard im Browser öffnen"), () => RunDashboard(worktree, "web"));
            var terminal = Entry(L("Open dashboard in &terminal", "Dashboard im &Terminal öffnen"), L("Open the repo dashboard in a terminal", "Das Repo-Dashboard in einem Terminal öffnen"), () => RunDashboard(worktree, "tui"));
            dashboardStatus = Entry("", "", () => RunDashboard(worktree, "web"));
            dashboardStop = Entry(L("&Stop web dashboard", "Web-Dashboard &beenden"), L("Stop the web dashboard started from this menu", "Das aus diesem Menü gestartete Web-Dashboard beenden"), () => RunDashboard(worktree, "stop"));
            foreach (var item in new ToolStripItem[] { web, terminal, dashboardStatus, dashboardStop, new ToolStripSeparator() }) menu.Items.Add(item);
            menu.Opening += (sender, args) => { if (!dashboardBusy) RunDashboard(worktree, "status"); };
            RenderDashboard();
        }

        static ToolStripMenuItem Entry(string title, string description, Action action)
        {
            var item = new ToolStripMenuItem(title) { ToolTipText = description, AccessibleDescription = description };
            item.Click += (sender, args) => action();
            return item;
        }

        void RenderDashboard()
        {
            var line = dashboard.Phase == "starting" ? L("Dashboard · Starting…", "Dashboard · Wird gestartet…") :
                dashboard.Phase == "running" ? L("Web dashboard · Running", "Web-Dashboard · Läuft") + (dashboard.Address == null ? "" : " · " + dashboard.Address) :
                dashboard.Phase == "failed" ? L("Dashboard · Failed", "Dashboard · Fehlgeschlagen") + (dashboard.Reason == null ? "" : " · " + dashboard.Reason) : null;
            dashboardStatus.Available = line != null;
            dashboardStatus.Text = line == null ? "" : line.Replace("&", "&&");
            dashboardStop.Available = dashboard.Stoppable;
        }

        void ReceiveDashboard(IDictionary<string, object> data)
        {
            if (quitting) return;
            dashboard.Apply(data, de ? "de" : "en");
            RenderDashboard();
        }

        async void RunDashboard(string worktree, string verb)
        {
            bool action = verb == "web" || verb == "tui";
            if (action) { dashboardBusy = true; ReceiveDashboard(new Dictionary<string, object> { { "state", "starting" } }); }
            var ui = TaskScheduler.FromCurrentSynchronizationContext();
            var answered = false;
            try
            {
                await Task.Run(() =>
                {
                    var own = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), @".local\bin\repo.exe");
                    var start = new ProcessStartInfo(File.Exists(own) ? own : "repo.exe", "\"./📜️script.ts\" dashboard " + verb)
                    {
                        UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, StandardOutputEncoding = System.Text.Encoding.UTF8,
                        WorkingDirectory = Path.Combine(worktree, "🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "🤝️shared-worktree", "👷️worker-status"),
                    };
                    start.EnvironmentVariables["SEMIO_LANGUAGE"] = de ? "de" : "en";
                    start.EnvironmentVariables["SEMIO_WORKSPACE_ROOT"] = worktree;
                    using (var process = Process.Start(start))
                    {
                        string line;
                        while ((line = process.StandardOutput.ReadLine()) != null)
                        {
                            Dictionary<string, object> data;
                            try { data = new JavaScriptSerializer().Deserialize<Dictionary<string, object>>(line); }
                            catch (ArgumentException) { continue; }
                            answered = true;
                            Task.Factory.StartNew(() => ReceiveDashboard(data), System.Threading.CancellationToken.None, TaskCreationOptions.None, ui);
                        }
                        process.WaitForExit();
                    }
                });
                if (action && !answered) throw new InvalidOperationException(L("The launcher gave no answer", "Der Starter antwortete nicht"));
            }
            catch (Exception error)
            {
                ReceiveDashboard(new Dictionary<string, object> { { "state", "failed" }, { "error", new Dictionary<string, object> { { "en", error.Message }, { "de", error.Message } } } });
            }
            finally { if (action) dashboardBusy = false; }
        }
    }
}
