using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace Semio.WorkerStatus
{
    /// <summary>🔐 The tab of the AI coding tools of this machine (🧬️accounts.json) and its publisher: the tray runs `🟨️accounts.mjs publish` now and every ten minutes, so the Windows worker reports like the service of macOS and Linux. The email of one tool is read only when the person presses "Show email", shown in this tab alone and dropped on refresh, selection change and hide; it is never written or logged.</summary>
    internal sealed partial class Tray
    {
        const string AccountsScript = "🟨️accounts.mjs";
        const int AccountsPublishMs = 600000;
        readonly System.Windows.Forms.Timer accountsTimer = new System.Windows.Forms.Timer();

        static Dictionary<string, object> RunAccounts(string worktree, string mesh, string arguments, CancellationToken cancellation)
        {
            var output = new StringBuilder();
            var code = RunRuntime(worktree, mesh, AccountsScript, arguments, cancellation, 120000, line => { lock (output) output.Append(line); });
            if (code != 0) throw new InvalidOperationException("accounts " + arguments.Split(' ')[0] + " " + code);
            return ActivityReader.Parse(output.ToString());
        }

        internal static string AccountState(Dictionary<string, object> row, bool german)
        {
            Func<string, string, string> say = (en, de) => german ? de : en;
            if (ActivityReader.Get(row, "supported") as bool? == false) return say("Not available", "Nicht verfügbar");
            if (ActivityReader.Get(row, "installed") as bool? != true) return say("Not installed", "Nicht installiert");
            var signedIn = ActivityReader.Get(row, "signedIn") as bool?;
            return signedIn == true ? say("Signed in", "Angemeldet") : signedIn == false ? say("Sign in", "Anmelden") : say("Unknown", "Unbekannt");
        }

        internal static List<Dictionary<string, object>> AccountRows(Dictionary<string, object> view)
        {
            var tools = ArrayOf<Dictionary<string, object>>(ActivityReader.Get(Child(view, "accounts") ?? new Dictionary<string, object>(), "tools")).ToDictionary(row => ActivityReader.Text(row, "id"));
            return ArrayOf<Dictionary<string, object>>(ActivityReader.Get(view, "catalog")).Select(entry =>
            {
                var merged = new Dictionary<string, object>(entry);
                Dictionary<string, object> tool;
                if (tools.TryGetValue(ActivityReader.Text(entry, "id"), out tool)) foreach (var pair in tool) merged[pair.Key] = pair.Value;
                return merged;
            }).ToList();
        }

        void StartAccountsPublisher(string worktree)
        {
            Action publish = () => Task.Run(() => { try { RunAccounts(worktree, mesh, "publish", CancellationToken.None); } catch (Exception) { } });
            accountsTimer.Interval = AccountsPublishMs;
            accountsTimer.Tick += (sender, args) => publish();
            accountsTimer.Start();
            publish();
        }

        void AddAccounts(TabControl tabs, string worktree)
        {
            var tab = new TabPage(L("Tool accounts", "Werkzeugkonten"));
            var list = new ListView { Dock = DockStyle.Fill, View = View.Details, FullRowSelect = true, GridLines = true, MultiSelect = false, AccessibleName = L("AI coding tools of this machine", "KI-Programmierwerkzeuge dieser Maschine") };
            list.Columns.Add(L("Tool", "Werkzeug"), 140);
            list.Columns.Add(L("Version", "Version"), 120);
            list.Columns.Add(L("Sign-in", "Anmeldung"), 110);
            list.Columns.Add(L("Plan", "Tarif"), 70);
            list.Columns.Add(L("Account fingerprint", "Konto-Fingerabdruck"), 120);
            list.Columns.Add(L("Where to sign in", "Wo anmelden"), 340);
            var bar = new FlowLayoutPanel { Dock = DockStyle.Top, AutoSize = true, Padding = new Padding(6) };
            var refresh = new Button { AutoSize = true, Text = L("Refresh", "Aktualisieren"), AccessibleName = L("Refresh tool accounts", "Werkzeugkonten aktualisieren") };
            var reveal = new Button { AutoSize = true, Text = L("Show email", "E-Mail anzeigen"), Enabled = false, AccessibleName = L("Show the email of the selected tool in this tab only", "E-Mail des gewählten Werkzeugs nur in diesem Tab anzeigen") };
            var status = new Label { AutoSize = true, Padding = new Padding(4, 6, 0, 0), AccessibleName = L("Tool accounts status", "Status der Werkzeugkonten") };
            var email = new TextBox { ReadOnly = true, Width = 260, AccessibleName = L("Email of the selected tool", "E-Mail des gewählten Werkzeugs") };
            foreach (Control control in new Control[] { refresh, reveal, email, status }) bar.Controls.Add(control);
            tab.Controls.Add(list);
            tab.Controls.Add(bar);
            tabs.TabPages.Add(tab);
            var rows = new List<Dictionary<string, object>>();
            Func<Dictionary<string, object>> selected = () => list.SelectedIndices.Count == 1 && list.SelectedIndices[0] < rows.Count ? rows[list.SelectedIndices[0]] : null;
            Func<Task> read = async () =>
            {
                refresh.Enabled = false;
                email.Text = "";
                status.Text = L("Reading the tools of this machine…", "Werkzeuge dieser Maschine werden gelesen…");
                try
                {
                    var view = await Task.Run(() => RunAccounts(worktree, mesh, "view", CancellationToken.None));
                    if (quitting) return;
                    rows = AccountRows(view);
                    list.BeginUpdate();
                    try
                    {
                        list.Items.Clear();
                        foreach (var row in rows)
                        {
                            var ready = ActivityReader.Get(row, "signedIn") as bool? == true || ActivityReader.Get(row, "supported") as bool? == false;
                            list.Items.Add(new ListViewItem(new[] { ActivityReader.Text(row, "name"), ActivityReader.Text(row, "version").Length == 0 ? "–" : ActivityReader.Text(row, "version"), AccountState(row, de),
                                ActivityReader.Text(row, "plan").Length == 0 ? "–" : ActivityReader.Text(row, "plan"), ActivityReader.Text(row, "fingerprint").Length == 0 ? "–" : ActivityReader.Text(row, "fingerprint"),
                                ready ? "–" : Localized(ActivityReader.Get(row, "login")) }));
                        }
                    }
                    finally { list.EndUpdate(); }
                    var missing = rows.Count(row => ActivityReader.Get(row, "supported") as bool? == true && (ActivityReader.Get(row, "installed") as bool? != true || ActivityReader.Get(row, "signedIn") as bool? == false));
                    status.Text = missing == 0 ? L("Every tool is ready", "Jedes Werkzeug ist bereit") : missing + " " + L("need a step", "brauchen einen Schritt");
                }
                catch (Exception) { if (!quitting) status.Text = L("Tool accounts unavailable.", "Werkzeugkonten nicht verfügbar."); }
                finally { refresh.Enabled = true; }
            };
            list.SelectedIndexChanged += (sender, args) =>
            {
                email.Text = "";
                var row = selected();
                reveal.Enabled = row != null && ActivityReader.Get(row, "installed") as bool? == true && ActivityReader.Get(row, "signedIn") as bool? != false;
            };
            reveal.Click += async (sender, args) =>
            {
                var row = selected();
                if (row == null) return;
                var id = ActivityReader.Text(row, "id");
                email.Text = L("Reading…", "Wird gelesen…");
                try
                {
                    var answer = await Task.Run(() => RunAccounts(worktree, mesh, "reveal " + id, CancellationToken.None));
                    if (selected() != row) return;
                    var found = ActivityReader.Get(answer, "email") as string;
                    email.Text = string.IsNullOrEmpty(found) ? L("The tool's local config holds no email", "Die lokale Konfiguration des Werkzeugs enthält keine E-Mail") : found;
                }
                catch (Exception) { email.Text = ""; }
            };
            refresh.Click += async (sender, args) => await read();
            window.VisibleChanged += (sender, args) => { if (!window.Visible) email.Text = ""; };
            bool loaded = false;
            tabs.SelectedIndexChanged += async (sender, args) => { if (tabs.SelectedTab == tab && !loaded) { loaded = true; await read(); } };
        }
    }
}
