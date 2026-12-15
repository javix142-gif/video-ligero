$ErrorActionPreference = "Stop"
$root = [System.IO.Path]::GetFullPath($PSScriptRoot) + [System.IO.Path]::DirectorySeparatorChar
$listener = $null
$port = 8765
$crlf = [string]([char]13) + [char]10

for ($candidate = 8765; $candidate -le 8785; $candidate++) {
    $test = $null
    try {
        $test = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $candidate)
        $test.Start()
        $listener = $test
        $port = $candidate
        break
    } catch {
        if ($test) { try { $test.Stop() } catch {} }
    }
}
if (-not $listener) { throw "No hay un puerto local libre entre 8765 y 8785." }

Write-Host ""
Write-Host "Video Ligero HTML disponible en http://127.0.0.1:$port/" -ForegroundColor Green
Write-Host "Servidor limitado a este computador. Cierra esta ventana para detenerlo."
Write-Host ""
try { Start-Process "http://127.0.0.1:$port/" } catch { Write-Warning "No se pudo abrir el navegador automáticamente. Abre manualmente http://127.0.0.1:$port/" }

function Get-MimeType([string]$path) {
    switch ([System.IO.Path]::GetExtension($path).ToLowerInvariant()) {
        ".html" { return "text/html; charset=utf-8" }
        ".js" { return "text/javascript; charset=utf-8" }
        ".css" { return "text/css; charset=utf-8" }
        ".wasm" { return "application/wasm" }
        ".json" { return "application/json; charset=utf-8" }
        ".svg" { return "image/svg+xml" }
        ".txt" { return "text/plain; charset=utf-8" }
        default { return "application/octet-stream" }
    }
}

try {
    while ($true) {
        $client = $listener.AcceptTcpClient()
        try {
            $stream = $client.GetStream()
            $reader = [System.IO.StreamReader]::new($stream, [System.Text.Encoding]::ASCII, $false, 1024, $true)
            $requestLine = $reader.ReadLine()
            if (-not $requestLine) { $client.Close(); continue }
            while ($true) {
                $headerLine = $reader.ReadLine()
                if ([string]::IsNullOrEmpty($headerLine)) { break }
            }

            $parts = $requestLine.Split(" ")
            if ($parts.Length -lt 2 -or ($parts[0] -ne "GET" -and $parts[0] -ne "HEAD")) {
                $body = [System.Text.Encoding]::UTF8.GetBytes("Method not allowed")
                $header = "HTTP/1.1 405 Method Not Allowed" + $crlf + "Content-Type: text/plain; charset=utf-8" + $crlf + "Content-Length: $($body.Length)" + $crlf + "Connection: close" + $crlf + $crlf
                $bytes = [System.Text.Encoding]::ASCII.GetBytes($header)
                $stream.Write($bytes, 0, $bytes.Length)
                if ($parts[0] -ne "HEAD") { $stream.Write($body, 0, $body.Length) }
                $client.Close()
                continue
            }

            $urlPath = ($parts[1] -split "\?")[0]
            $relative = [System.Uri]::UnescapeDataString($urlPath.TrimStart("/"))
            if ([string]::IsNullOrWhiteSpace($relative)) { $relative = "index.html" }
            $fullPath = [System.IO.Path]::GetFullPath([System.IO.Path]::Combine($root, $relative))

            if (-not $fullPath.StartsWith($root, [System.StringComparison]::OrdinalIgnoreCase) -or -not [System.IO.File]::Exists($fullPath)) {
                $body = [System.Text.Encoding]::UTF8.GetBytes("Not found")
                $header = "HTTP/1.1 404 Not Found" + $crlf + "Content-Type: text/plain; charset=utf-8" + $crlf + "Content-Length: $($body.Length)" + $crlf + "Connection: close" + $crlf + $crlf
                $bytes = [System.Text.Encoding]::ASCII.GetBytes($header)
                $stream.Write($bytes, 0, $bytes.Length)
                if ($parts[0] -ne "HEAD") { $stream.Write($body, 0, $body.Length) }
                $client.Close()
                continue
            }

            $fileInfo = [System.IO.FileInfo]::new($fullPath)
            $mime = Get-MimeType $fullPath
            $header = "HTTP/1.1 200 OK" + $crlf + "Content-Type: $mime" + $crlf + "Content-Length: $($fileInfo.Length)" + $crlf + "Cache-Control: no-store" + $crlf + "Cross-Origin-Opener-Policy: same-origin" + $crlf + "Cross-Origin-Embedder-Policy: require-corp" + $crlf + "Cross-Origin-Resource-Policy: same-origin" + $crlf + "Connection: close" + $crlf + $crlf
            $headerBytes = [System.Text.Encoding]::ASCII.GetBytes($header)
            $stream.Write($headerBytes, 0, $headerBytes.Length)

            if ($parts[0] -ne "HEAD") {
                $fileStream = [System.IO.File]::OpenRead($fullPath)
                try {
                    $buffer = New-Object byte[] 65536
                    while (($read = $fileStream.Read($buffer, 0, $buffer.Length)) -gt 0) {
                        $stream.Write($buffer, 0, $read)
                    }
                } finally { $fileStream.Dispose() }
            }
            $client.Close()
        } catch {
            try { $client.Close() } catch {}
        }
    }
} finally {
    if ($listener) { $listener.Stop() }
}
