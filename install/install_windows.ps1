param(
    [Parameter(Mandatory = $true)]
    [string]$NodeId,

    [Parameter(Mandatory = $false)]
    [string]$PeerUrl = "",

    [string[]]$TailscaleUser = @(),
    [string[]]$Workspace = @(),
    [int]$Port = 8765,
    [switch]$AllowTaggedPeers,
    [switch]$AllowArbitraryPaths,
    [switch]$DisableSleep,
    [switch]$Elevated,
    [string]$TailscaleAuthKey = "",
    [string]$BinPath = ""
)

$ErrorActionPreference = "Stop"

if ($Elevated) {
    $Principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
    if (-not $Principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw "Re-run with -Elevated from an Administrator PowerShell prompt."
    }
}

# Resolve antico.exe
if (-not $BinPath) {
    $ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
    $Candidates = @(
        (Join-Path $ScriptDir "..\antico.exe"),
        (Join-Path $ScriptDir "..\dist\antico.exe"),
        (Join-Path $ScriptDir "antico.exe")
    )
    foreach ($c in $Candidates) {
        if (Test-Path $c) { $BinPath = (Resolve-Path $c).Path; break }
    }
}
if (-not $BinPath -or -not (Test-Path $BinPath)) {
    throw "antico.exe not found. Pass -BinPath or place antico.exe next to this script."
}

$InstallDir = Join-Path $env:LOCALAPPDATA "antico"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$InstalledExe = Join-Path $InstallDir "antico.exe"
Copy-Item -Force $BinPath $InstalledExe

# Optional Tailscale auto-join
if ($TailscaleAuthKey) {
    if (-not (Get-Command tailscale -ErrorAction SilentlyContinue)) {
        Write-Warning "Tailscale CLI not found. Install Tailscale first: https://tailscale.com/download/windows"
    } else {
        tailscale up --authkey=$TailscaleAuthKey --hostname=$NodeId
    }
}

# Auto-detect MagicDNS URL if not provided
if (-not $PeerUrl -and (Get-Command tailscale -ErrorAction SilentlyContinue)) {
    try {
        $TsStatus = tailscale status --json | ConvertFrom-Json
        $DnsName = $TsStatus.Self.DNSName.TrimEnd('.')
        if ($DnsName) {
            $PeerUrl = "https://$DnsName"
            Write-Host "Auto-detected Tailscale URL: $PeerUrl"
        }
    } catch {}
}
if (-not $PeerUrl) {
    throw "Could not determine -PeerUrl automatically. Pass -PeerUrl https://<node>.<tailnet>.ts.net"
}

$AnticoDir = Join-Path $env:USERPROFILE ".antico"
$ConfigPath = Join-Path $AnticoDir "config.json"
$TokenPath = Join-Path $AnticoDir "token"

# Initialize config if missing
if (-not (Test-Path $ConfigPath)) {
    $InitArgs = @("init", "--node-id", $NodeId, "--peer-url", $PeerUrl, "--port", "$Port")
    foreach ($u in $TailscaleUser) { $InitArgs += @("--tailscale-user", $u) }
    foreach ($w in $Workspace) { $InitArgs += @("--workspace", $w) }
    if ($AllowTaggedPeers) { $InitArgs += "--allow-tagged-peers" }
    if ($AllowArbitraryPaths) { $InitArgs += "--allow-arbitrary-paths" }
    & $InstalledExe @InitArgs
} else {
    Write-Host "Existing config found at $ConfigPath; keeping current token and settings."
}

# Lock down token file ACL
if (Test-Path $TokenPath) {
    icacls $TokenPath /inheritance:r | Out-Null
    icacls $TokenPath /grant:r "${env:USERNAME}:(F)" | Out-Null
}

# Expose via Tailscale Serve (loopback only -> HTTPS MagicDNS)
if (Get-Command tailscale -ErrorAction SilentlyContinue) {
    tailscale serve --bg "http://127.0.0.1:$Port"
} else {
    Write-Warning "tailscale CLI not found on PATH; run 'tailscale serve --bg http://127.0.0.1:$Port' after installing Tailscale."
}

# Register user-session Scheduled Task (required for native GDI screenshots)
$TaskName = "AnticoDaemon"
$UserSid = ([System.Security.Principal.WindowsIdentity]::GetCurrent()).User.Value
$RunLevel = if ($Elevated) { "HighestAvailable" } else { "LeastPrivilege" }

$TaskXml = @"
<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Antico remote node daemon</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>$UserSid</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>$UserSid</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>$RunLevel</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure>
      <Interval>PT1M</Interval>
      <Count>999</Count>
    </RestartOnFailure>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>$InstalledExe</Command>
      <Arguments>serve --config "$ConfigPath"</Arguments>
    </Exec>
  </Actions>
</Task>
"@

if (Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue) {
    Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
}
Get-CimInstance Win32_Process -Filter "Name = 'antico.exe'" -ErrorAction SilentlyContinue |
    Where-Object { $_.CommandLine -and $_.CommandLine -match '\bserve\b' } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }

$WaitDeadline = (Get-Date).AddSeconds(5)
while ((Get-Date) -lt $WaitDeadline) {
    $Listening = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue
    if (-not $Listening) { break }
    Start-Sleep -Milliseconds 200
}

Register-ScheduledTask -TaskName $TaskName -Xml $TaskXml -Force | Out-Null
Start-ScheduledTask -TaskName $TaskName
Start-Sleep -Seconds 2

try {
    $Health = Invoke-RestMethod -Uri "http://127.0.0.1:$Port/healthz" -TimeoutSec 5
    Write-Host "OK: AnticoDaemon running -> $($Health | ConvertTo-Json -Compress)"
} catch {
    Write-Warning "Daemon started but /healthz probe failed: $_"
}

# Optionally disable AC/DC sleep, lid-close sleep, hibernate, and NIC power-saving so this node stays reachable 24/7
# (screen can still turn off; never modifies CPU boost / processor-boost settings)
if ($DisableSleep) {
    powercfg /change standby-timeout-ac 0
    powercfg /change hibernate-timeout-ac 0
    powercfg /change standby-timeout-dc 0
    powercfg /change hibernate-timeout-dc 0
    powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION 0
    powercfg /setdcvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION 0
    powercfg /hibernate off
    # Modern Standby (S0ix): keep network connectivity active in standby (CONNECTIVITYINSTANDBY=1)
    powercfg /setacvalueindex SCHEME_CURRENT SUB_NONE F15576E8-98B7-4186-B944-EAFA664402D9 1
    powercfg /setdcvalueindex SCHEME_CURRENT SUB_NONE F15576E8-98B7-4186-B944-EAFA664402D9 1
    powercfg /setactive SCHEME_CURRENT

    # Best-effort physical NIC power-save disable without restarting the active adapter
    try {
        Get-NetAdapter -Physical -ErrorAction SilentlyContinue | ForEach-Object {
            try {
                Disable-NetAdapterPowerManagement -Name $_.Name -DeviceSleepOnDisconnect -SelectiveSuspend -NoRestart -ErrorAction SilentlyContinue
            } catch {}
            try {
                $pnpId = $_.PnPDeviceID
                if ($pnpId) {
                    Get-CimInstance -Namespace root\WMI -ClassName MSPower_DeviceEnable -ErrorAction SilentlyContinue |
                        Where-Object { $_.InstanceName -and $_.InstanceName.StartsWith($pnpId, [System.StringComparison]::OrdinalIgnoreCase) } |
                        ForEach-Object {
                            Set-CimInstance -InputObject $_ -Property @{ Enable = $false } -ErrorAction SilentlyContinue
                        }
                }
            } catch {}
        }
    } catch {}

    Write-Host "Configured always-awake power policy (AC/DC sleep, hibernate, lid-close=0; hibernate off; CONNECTIVITYINSTANDBY=1; NIC power-save disabled best-effort)."
}

Write-Host ""
Write-Host "Installed binary: $InstalledExe"
Write-Host "Token file:       $TokenPath"
Write-Host "Web UI:           $($PeerUrl.TrimEnd('/'))/ui (live desktop control; authenticate with token file)"
Write-Host "Firewall/Tailscale: kept bound to 127.0.0.1:$Port and served exclusively over Tailscale HTTPS (no public firewall rule needed)."
if (-not $DisableSleep) {
    Write-Host "Tip: re-run with -DisableSleep (or run 'powercfg /change standby-timeout-ac 0') so this node stays reachable."
}
