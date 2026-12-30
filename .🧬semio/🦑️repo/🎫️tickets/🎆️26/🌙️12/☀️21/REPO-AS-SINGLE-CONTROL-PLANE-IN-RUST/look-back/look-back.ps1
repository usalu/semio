# Names the private files that this machine's mesh gate has handed to other machines, as far as its kept answers reach. Prints date, asking machine and file name, never content; changes nothing.
# Nennt die privaten Dateien, die das Mesh-Gate dieses Rechners an andere Rechner ausgegeben hat. Zeigt Datum, fragenden Rechner und Dateiname, nie den Inhalt; aendert nichts.
$folder = Join-Path $env:USERPROFILE 'AppData\Local\semio\fleet\mesh\gate-transcripts'
$part = '^(\.env.*|secrets?|machine\.json|keys\.json|authorized_keys|\.netrc|\.npmrc|id_(rsa|dsa|ecdsa|ed25519).*|.*\.(pem|key|p12|pfx|ppk|jks|keystore)|\d+-git-config)$'
$head = '^(\xEF\xBB\xBF)?(-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY|---- BEGIN SSH2 .*PRIVATE KEY|PuTTY-User-Key-File-)'
$found = 0; $unread = 0; $times = @()
foreach ($file in @(Get-ChildItem -LiteralPath $folder -Filter *.json -File -ErrorAction SilentlyContinue)) {
  try {
    $record = Get-Content -LiteralPath $file.FullName -Raw -Encoding UTF8 | ConvertFrom-Json -ErrorAction Stop
    $answer = $record.stdout | ConvertFrom-Json -ErrorAction Stop
    $times += [long]$record.atMs
    $when = [DateTimeOffset]::FromUnixTimeMilliseconds([long]$record.atMs).LocalDateTime.ToString('yyyy-MM-dd HH:mm')
    foreach ($row in @(@($answer.rows) + @($answer.result.rows) + @($answer.value.rows))) {
      if ($null -eq $row -or -not ($row.base64 -is [string])) { continue }
      $name = (@($row.entry, $row.path) | Where-Object { $_ }) -join '/'
      $size = [Math]::Min(400, $row.base64.Length); $size -= $size % 4
      $start = [Text.Encoding]::GetEncoding(28591).GetString([Convert]::FromBase64String($row.base64.Substring(0, $size)))
      if (@("$name/$($row.name)" -split '[\\/]' | Where-Object { $_ -match $part }).Count -gt 0 -or $start -cmatch $head) { $found++; "$when $($record.peer) $name" }
    }
  } catch { $unread++ }
}
$oldest = if ($times.Count) { [DateTimeOffset]::FromUnixTimeMilliseconds(($times | Measure-Object -Minimum).Minimum).LocalDateTime.ToString('yyyy-MM-dd HH:mm') } else { '-' }
"found / gefunden: $found; answers looked at / gepruefte Antworten: $($times.Count); unreadable / nicht lesbar: $unread; reaching back to / reicht zurueck bis: $oldest"
