using System;
using System.ComponentModel;
using System.IO;
using System.Security;
using System.ServiceProcess;
using Microsoft.Win32;

namespace Semio.WorkerStatus
{
    internal static class Services
    {
        internal static bool IsFleetSshImage(string image, string fleetConfig)
        {
            if (string.IsNullOrEmpty(image)) return false;
            var command = image.Trim();
            return command.EndsWith(" -f \"" + fleetConfig + "\"", StringComparison.OrdinalIgnoreCase) ||
                command.EndsWith(" -f " + fleetConfig, StringComparison.OrdinalIgnoreCase);
        }

        internal static string FleetSsh()
        {
            try
            {
                var config = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData), "ssh", "semio-fleet.conf");
                using (var key = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Services\sshd"))
                {
                    if (key == null || !IsFleetSshImage(key.GetValue("ImagePath") as string, config)) return "missing";
                }
                using (var service = new ServiceController("sshd"))
                    return service.Status == ServiceControllerStatus.Running ? "running" : "stopped";
            }
            catch (InvalidOperationException) { return "unknown"; }
            catch (Win32Exception) { return "unknown"; }
            catch (UnauthorizedAccessException) { return "unknown"; }
            catch (SecurityException) { return "unknown"; }
        }
    }
}
