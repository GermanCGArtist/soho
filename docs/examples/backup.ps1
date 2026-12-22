# Verify a Soho repository, back up a stopped world into it, then verify again.
# Usage: .\backup.ps1 -World <folder or zip> -Repo <repository folder> [-TestRestore <new folder>]
# Use -TestRestore regularly: only a restore proves that the snapshot can be restored.
# Put soho on your PATH, or set the SOHO environment variable to the executable.
param(
    [Parameter(Mandatory = $true)][string]$World,
    [Parameter(Mandatory = $true)][string]$Repo,
    [string]$TestRestore
)
$ErrorActionPreference = 'Stop'
$soho = if ($env:SOHO) { $env:SOHO } else { 'soho' }

function Invoke-Soho {
    & $soho @args
    if ($LASTEXITCODE -ne 0) { throw "soho $($args[0]) failed with exit code $LASTEXITCODE" }
}

if (-not (Test-Path -LiteralPath $World)) { throw "World not found: $World" }
if (-not (Test-Path -LiteralPath (Join-Path $Repo 'SOHO'))) { Invoke-Soho init $Repo }
if (Test-Path -LiteralPath (Join-Path $Repo 'pending')) {
    throw "An earlier backup did not finish. See docs/troubleshooting.md before moving $Repo\pending."
}

# Stops on damage that verify can see. It cannot see a lost or deleted snapshot folder: if one is gone, or repair
# cannot fix a damaged one, start a new repository. Backups there can succeed and still be impossible to restore.
Invoke-Soho verify $Repo

# Sortable and free of characters that Soho rejects in an ID.
$id = (Get-Date).ToUniversalTime().ToString("yyyy-MM-dd_HH-mm-ss'Z'")
Invoke-Soho backup $Repo $World $id
Invoke-Soho verify $Repo
Write-Host "Backup $id written and the repository files passed verify."

if ($TestRestore) {
    Invoke-Soho restore $Repo $id $TestRestore
    Write-Host "Restored $id to $TestRestore. Check it, then delete it yourself."
} else {
    Write-Host "Restore not tested. Run with -TestRestore <new folder> to test it."
}
