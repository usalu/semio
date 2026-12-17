using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;

namespace Semio.WorkerStatus
{
    internal sealed class Activity
    {
        internal long At;
        internal string Id, Peer, Verb, State, Capture;
        internal long? DurationMs, ExitCode;
    }

    internal static class ActivityReader
    {
        const int ReadLimit = 1024 * 1024;
        const long MaximumTimestamp = 253402300799999;
        static readonly Regex Peer = new Regex("^[a-z0-9][a-z0-9-]{0,39}$");
        static readonly Regex Verb = new Regex("^[a-z][a-z-]{0,39}$");
        static readonly Regex Id = new Regex("^[a-f0-9]{32}$");

        internal static Dictionary<string, object> Parse(string text)
        {
            return new JavaScriptSerializer().Deserialize<Dictionary<string, object>>(text);
        }

        internal static Dictionary<string, object> Read(string path)
        {
            return Lines(path).FirstOrDefault() ?? new Dictionary<string, object>();
        }

        internal static IEnumerable<Dictionary<string, object>> Lines(string path)
        {
            var rows = new List<Dictionary<string, object>>();
            try
            {
                using (var stream = File.Open(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
                {
                    if (stream.Length > ReadLimit) stream.Seek(-ReadLimit, SeekOrigin.End);
                    bool skipped = stream.Position != 0;
                    using (var reader = new StreamReader(stream, Encoding.UTF8))
                    {
                        if (skipped) reader.ReadLine();
                        while (!reader.EndOfStream)
                        {
                            var line = reader.ReadLine();
                            try { var row = Parse(line); if (row != null) rows.Add(row); }
                            catch (ArgumentException) { }
                            catch (InvalidOperationException) { }
                        }
                    }
                }
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
            return rows;
        }

        internal static object Get(Dictionary<string, object> row, string key)
        {
            object value;
            return row.TryGetValue(key, out value) ? value : null;
        }

        internal static string Text(Dictionary<string, object> row, string key)
        {
            return Get(row, key) as string ?? "";
        }

        internal static long Number(Dictionary<string, object> row, string key)
        {
            var value = Get(row, key);
            return value is int || value is long ? Convert.ToInt64(value) : 0;
        }

        internal static long? OptionalNumber(Dictionary<string, object> row, string key)
        {
            var value = Get(row, key);
            return value is int || value is long ? (long?)Convert.ToInt64(value) : null;
        }

        internal static Dictionary<string, object> Transcript(string mesh, Activity activity)
        {
            if (activity.Capture != "present" || !Id.IsMatch(activity.Id ?? "")) return null;
            try
            {
                var file = Path.Combine(mesh, "gate-transcripts", activity.Id + ".json");
                var parsed = new JavaScriptSerializer { MaxJsonLength = 16 * ReadLimit }.Deserialize<Dictionary<string, object>>(File.ReadAllText(file));
                return parsed != null && Text(parsed, "id") == activity.Id ? parsed : null;
            }
            catch (IOException) { return null; }
            catch (UnauthorizedAccessException) { return null; }
            catch (ArgumentException) { return null; }
            catch (InvalidOperationException) { return null; }
        }

        internal static bool Alive(long pid, long startedAt)
        {
            if (pid <= 0 || pid > int.MaxValue) return false;
            try
            {
                using (var process = Process.GetProcessById((int)pid))
                    return !process.HasExited && new DateTimeOffset(process.StartTime).ToUnixTimeMilliseconds() <= startedAt;
            }
            catch (ArgumentException) { return false; }
            catch (InvalidOperationException) { return false; }
            catch (System.ComponentModel.Win32Exception) { return false; }
        }

        internal static Activity[] Project(IEnumerable<Dictionary<string, object>> starts,
            IEnumerable<Dictionary<string, object>> completed, Func<long, long, bool> alive)
        {
            var result = new List<Activity>();
            var finished = new HashSet<string>();
            foreach (var row in completed)
            {
                var at = Number(row, "atMs");
                var peer = Text(row, "peer");
                var verb = Text(row, "verb");
                var id = Text(row, "id");
                var ok = Get(row, "ok");
                if (at <= 0 || at > MaximumTimestamp || !Peer.IsMatch(peer) || !(ok is bool)) continue;
                if (Id.IsMatch(id) && !finished.Add(id)) continue;
                result.Add(new Activity { At = at, Id = id, Peer = peer, Verb = Verb.IsMatch(verb) ? verb : "",
                    Capture = Text(row, "capture"), DurationMs = OptionalNumber(row, "durationMs"), ExitCode = OptionalNumber(row, "exitCode"),
                    State = (bool)ok ? "succeeded" : Verb.IsMatch(verb) ? "failed" : "refused" });
            }
            foreach (var row in starts)
            {
                var id = Text(row, "id");
                var at = Number(row, "atMs");
                var peer = Text(row, "peer");
                var verb = Text(row, "verb");
                var pid = Number(row, "pid");
                if (Number(row, "version") != 1 || at <= 0 || at > MaximumTimestamp || !Id.IsMatch(id) || !Peer.IsMatch(peer) ||
                    !Verb.IsMatch(verb) || pid <= 0 || !finished.Add(id)) continue;
                result.Add(new Activity { At = at, Peer = peer, Verb = verb, State = alive(pid, at) ? "running" : "interrupted" });
            }
            return result.OrderByDescending(row => row.At).ToArray();
        }
    }

    internal sealed class ActivityJournal
    {
        readonly string file;
        DateTime updated;
        long length = -1;
        Dictionary<string, object>[] rows = new Dictionary<string, object>[0];

        internal ActivityJournal(string file) { this.file = file; }

        internal Dictionary<string, object>[] Read()
        {
            var info = new FileInfo(file);
            if (!info.Exists) { length = -1; return new Dictionary<string, object>[0]; }
            if (info.Length == length && info.LastWriteTimeUtc == updated) return rows;
            length = info.Length;
            updated = info.LastWriteTimeUtc;
            rows = ActivityReader.Lines(file).ToArray();
            return rows;
        }
    }
}
