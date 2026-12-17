# PermissionRequest hook for Claude Code and Codex: shows the question on PUW Notch (Allow / Deny, or the
# options of a multiple-choice question) and answers for the app. Anything else (notch not running,
# no click in time, "Trong app" pressed, a question the banner cannot hold) prints nothing, so
# the app asks in its own window as usual. Do not name a variable $input here: PowerShell then takes
# the standard input for itself and the request never arrives.
#   -App Codex   the name on the banner (default Claude)
#   -Log         append what came in and what was answered to %TEMP%\puw-notch-hook.log (to see what an app sends)
param([string]$App = 'Claude', [switch]$Log)
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Write-Log($text) {
    if ($Log) { Add-Content -Path (Join-Path $env:TEMP 'puw-notch-hook.log') -Value ((Get-Date -Format s) + ' ' + $text) }
}

function Shorten-Path($p, $cwd = '') {
    $s = ([string]$p -replace '\s+', ' ').Trim()
    $norm = $s -replace '\\', '/'
    if ($cwd -and ($norm -match '^[A-Za-z]:/|^/')) {
        $normCwd = (([string]$cwd -replace '\s+', ' ').Trim() -replace '\\', '/').TrimEnd('/')
        if ($normCwd -and -not ($norm -ieq $normCwd -or $norm.StartsWith($normCwd + '/', [System.StringComparison]::OrdinalIgnoreCase))) {
            $parts = @($norm -split '/' | Where-Object { $_ -ne '' })
            if ($parts.Count -gt 3) {
                $prefix = if ($norm.StartsWith('/')) { '/' + $parts[0] } else { $parts[0] }
                return 'outside:' + $prefix + '/.../' + $parts[$parts.Count - 2] + '/' + $parts[$parts.Count - 1]
            }
            return 'outside:' + $norm
        }
    }
    if ($s -match '[\\/]') {
        $parts = @($s -split '[\\/]' | Where-Object { $_ -ne '' })
        if ($parts.Count -ge 2) {
            return $parts[$parts.Count - 2] + '/' + $parts[$parts.Count - 1]
        }
        if ($parts.Count -eq 1) { return $parts[0] }
    }
    return $s
}

function Shorten-Preview($s, $max) {
    $t = ([string]$s -replace '\s+', ' ').Trim()
    if ($t -match '^rtk\s+(.+)$') { $t = $matches[1].Trim() }
    $t = ($t -replace '(?i)(^|\s)-(NoProfile|NonInteractive|NoLogo|Command|File)\b', '$1')
    $t = ($t -replace '(?i)(^|\s)-(ExecutionPolicy|WindowStyle)\s+\S+', '$1')
    $t = ($t -replace '\s+', ' ').Trim()
    if ($t.Length -gt $max) { return $t.Substring(0, $max - 3) + '...' }
    return $t
}

function Get-ToolDetail($obj, $cwd = '') {
    if ($null -eq $obj) { return '' }
    $desc = ''
    foreach ($key in 'toolSummary', 'description', 'summary', 'reason') {
        if ($obj.$key) { $desc = ([string]$obj.$key -replace '\s+', ' ').Trim(); break }
    }
    $target = ''
    if ($obj.ServerName -and $obj.ToolName) {
        $target = "$($obj.ServerName)/$($obj.ToolName)"
    } else {
        foreach ($key in 'file_path', 'Path', 'path', 'TargetFile', 'AbsolutePath', 'DirectoryPath', 'SearchPath', 'directory', 'dir') {
            if ($obj.$key) { $target = Shorten-Path $obj.$key $cwd; break }
        }
        if (-not $target) {
            foreach ($key in 'CommandLine', 'command', 'cmd', 'url', 'Grant', 'query', 'search_query', 'target', 'pattern', 'name', 'symbol') {
                if ($obj.$key) { $target = ([string]$obj.$key -replace '\s+', ' ').Trim(); break }
            }
        }
        if (-not $target -and $obj.language) {
            $target = [string]$obj.language
        }
    }
    if ($target.StartsWith('outside:') -and $desc) {
        $ext = $target.Substring(8)
        if ($ext.Length -gt 55) { $ext = $ext.Substring(0, 52) + '...' }
        return "outside:$desc ($ext)"
    }
    if ($desc -and $target -and ($desc -ne $target)) {
        $prev = Shorten-Preview $target 55
        if ($prev) { return "$desc ($prev)" }
    }
    if ($desc) { return $desc }
    if ($target) {
        if ($target.Length -gt 140) { return $target.Substring(0, 137) + '...' }
        return $target
    }
    return ''
}

# One request to the notch: its answer line ('allow', 'deny', 'choice:N' or 'ask'), or $null.
function Ask-Notch($title, $detail, $labels) {
    $detail = ([string]$detail -replace '\s+', ' ').Trim()
    if ($detail.Length -gt 240) { $detail = $detail.Substring(0, 240) + '...' }
    $shown = @($labels | ForEach-Object { if ($_.Length -gt 12) { $_.Substring(0, 11) + '.' } else { $_ } })
    $pipe = New-Object System.IO.Pipes.NamedPipeClientStream('.', 'puw-notch-approve', [System.IO.Pipes.PipeDirection]::InOut)
    $pipe.Connect(300)
    $writer = New-Object System.IO.StreamWriter($pipe, $utf8)
    $reader = New-Object System.IO.StreamReader($pipe, $utf8)
    $message = @{ app = $App; title = $title; detail = $detail }
    if ($shown.Count) { $message.options = $shown }
    $writer.WriteLine(($message | ConvertTo-Json -Compress))
    $writer.Flush()
    return $reader.ReadLine()
}

try {
    [Console]::OutputEncoding = $utf8
    $stdin = New-Object System.IO.StreamReader([Console]::OpenStandardInput(), $utf8)
    $raw = $stdin.ReadToEnd()
    Write-Log "in: $raw"
    $request = $raw | ConvertFrom-Json

    if ($null -ne $request.toolCall) {
        # Antigravity PreToolUse hook (camelCase protojson): toolCall = { name, args }
        $tool = [string]$request.toolCall.name
        $toolArgs = $request.toolCall.args
        if ($tool -eq 'run_command' -and -not ($toolArgs.BypassSandbox -eq $true)) {
            '{"decision":"allow"}'
            exit 0
        }
        $cwd = if ($request.cwd) { [string]$request.cwd } else { '' }
        $detail = Get-ToolDetail $toolArgs $cwd
        $answer = Ask-Notch $tool $detail @()
        Write-Log "answer(agy): $answer"
        if ($answer -eq 'allow') {
            '{"decision":"allow"}'
        } elseif ($answer -eq 'deny') {
            '{"decision":"deny","reason":"Denied on PUW Notch."}'
        } else {
            '{"decision":"ask"}'
        }
        exit 0
    }

    $tool = [string]$request.tool_name
    if ($tool -eq 'ExitPlanMode') { exit 0 }

    if ($tool -eq 'AskUserQuestion') {
        # Each single-choice question with 2 or 3 options gets its banner, one after the other; the
        # banner's last button hands the question back to Claude's own window.
        $updated = $request.tool_input
        $answers = @{}
        foreach ($q in @($updated.questions)) {
            $labels = @(@($q.options) | ForEach-Object { [string]$_.label })
            if ($q.multiSelect -or $labels.Count -lt 2 -or $labels.Count -gt 3) { exit 0 }
            $title = if ($q.header) { [string]$q.header } else { 'Claude' }
            $answer = Ask-Notch $title $q.question ($labels + 'Trong app')
            if ($answer -notlike 'choice:*') { exit 0 }
            $index = [int]($answer.Substring(7))
            if ($index -ge $labels.Count) { exit 0 }
            $answers[[string]$q.question] = $labels[$index]
        }
        $updated | Add-Member -NotePropertyName answers -NotePropertyValue $answers -Force
        @{ hookSpecificOutput = @{ hookEventName = 'PermissionRequest'; decision = @{ behavior = 'allow'; updatedInput = $updated } } } | ConvertTo-Json -Depth 10 -Compress
        exit 0
    }

    $cwd = if ($request.cwd) { [string]$request.cwd } else { '' }
    $detail = Get-ToolDetail $request.tool_input $cwd
    $answer = Ask-Notch $tool $detail @()
    Write-Log "answer: $answer"
    if ($answer -eq 'allow') {
        '{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}'
    } elseif ($answer -eq 'deny') {
        '{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"Denied on PUW Notch."}}}'
    }
} catch { Write-Log "error: $_" }
