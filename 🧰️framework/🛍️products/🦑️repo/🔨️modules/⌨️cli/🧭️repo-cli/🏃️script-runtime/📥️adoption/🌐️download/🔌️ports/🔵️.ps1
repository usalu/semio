$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$uri = [Uri]::new($env:SEMIO_TRANSPORT_URL)
$request = [Net.HttpWebRequest]::Create($uri)
$request.AllowAutoRedirect = $false
$request.Timeout = 30000
$request.ReadWriteTimeout = 30000
if ($env:SEMIO_TRANSPORT_LOCAL -eq '1') { $request.Proxy = $null }
try { $response = $request.GetResponse() }
catch [Net.WebException] {
    if ($null -eq $_.Exception.Response) { throw }
    $response = $_.Exception.Response
}
try {
    $status = [int]$response.StatusCode
    $location = $response.Headers['Location']
    if ($status -eq 200) { $response.GetResponseStream().CopyTo([Console]::OpenStandardOutput()) }
    [Console]::Error.WriteLine('@repo-runtime:' + $status)
    if ($location) { [Console]::Error.WriteLine([Uri]::new($uri, $location).AbsoluteUri) }
    else { [Console]::Error.WriteLine('') }
} finally { $response.Dispose() }
