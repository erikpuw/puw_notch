param([string]$HookPath = (Join-Path $PSScriptRoot 'puw-notch-approve.ps1'))
$ErrorActionPreference = 'Stop'
$tokens = $null
$parseErrors = $null
$ast = [System.Management.Automation.Language.Parser]::ParseFile($HookPath, [ref]$tokens, [ref]$parseErrors)
if ($parseErrors.Count) { throw ($parseErrors | Out-String) }
foreach ($fnName in 'Shorten-Path', 'Shorten-Preview', 'Get-ToolDetail') {
    $fn = $ast.Find({ param($node) $node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq $fnName }, $true)
    if (-not $fn) { throw "$fnName is missing." }
    . ([scriptblock]::Create($fn.Extent.Text))
}
function Assert-Equal($actual, $expected, $label) {
    if ($actual -cne $expected) { throw "$label expected [$expected], got [$actual]" }
}

$bash = '{"command":"git status -s","description":"Check repository status"}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $bash) 'Check repository status (git status -s)' 'Claude/Codex Bash with description shows concise command'

$agyCmd = '{"CommandLine":"rtk cargo test","toolSummary":"Run Rust tests","BypassSandbox":true}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $agyCmd) 'Run Rust tests (cargo test)' 'Antigravity run_command strips rtk and shows command'

$agyMcp = '{"ServerName":"gitnexus","ToolName":"impact","Arguments":{"target":"foo"}}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $agyMcp) 'gitnexus/impact' 'Antigravity call_mcp_tool'

$edit = '{"file_path":"E:\\workspace\\puw-notch\\src\\main.rs","old_string":"a","new_string":"b"}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $edit 'E:\workspace\puw-notch') 'src/main.rs' 'Edit inside cwd shortens file path'

$outsideRead = '{"file_path":"C:\\Users\\erikpuw\\.gemini\\MEMORY.md"}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $outsideRead 'E:\workspace\puw-notch') 'outside:C:/.../.gemini/MEMORY.md' 'Read outside cwd marks outside:'

$customPerm = '{"Grant":"clipboard:read"}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $customPerm) 'clipboard:read' 'ask_custom_permission extracts Grant'

$rawMcp = '{"language":"javascript","cwd":"E:\\workspace\\jarvis","code":"const fs = require(\"fs\");"}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $rawMcp) 'javascript' 'MCP without description shows language without raw code dump'

$bashNoDesc = '{"command":"git status -s"}' | ConvertFrom-Json
Assert-Equal (Get-ToolDetail $bashNoDesc) 'git status -s' 'Bash without description passes command for Rust to summarize'

Assert-Equal (Get-ToolDetail $null) '' 'null input'

$wire = @{ app = 'Codex'; title = 'Bash'; detail = (Get-ToolDetail $bash) } | ConvertTo-Json -Compress
Assert-Equal (($wire | ConvertFrom-Json).detail) 'Check repository status (git status -s)' 'pipe JSON round trip'

Write-Output 'PASS: 10 approval formatting checks; hook syntax valid.'
