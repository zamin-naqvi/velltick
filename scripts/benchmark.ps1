$ErrorActionPreference = 'Stop'
$env:VELLTICK_HOME = Join-Path $PWD 'target/bench'
$exe = (Resolve-Path 'target/release/velltick.exe').Path
$start = Get-Date
$proc = Start-Process -FilePath $exe -ArgumentList '--bench' -PassThru
$logical = [Environment]::ProcessorCount
$rows = foreach ($second in 1..45) {
    Start-Sleep -Seconds 1
    $proc.Refresh()
    if ($proc.HasExited) { break }
    $win = Get-CimInstance Win32_Process -Filter "ProcessId = $($proc.Id)"
    [PSCustomObject]@{
        Elapsed = ((Get-Date) - $start).TotalSeconds
        CpuSeconds = $proc.TotalProcessorTime.TotalSeconds
        WorkingSetMiB = $proc.WorkingSet64 / 1MB
        PrivateMiB = $proc.PrivateMemorySize64 / 1MB
        ReadBytes = $win.ReadTransferCount
        WriteBytes = $win.WriteTransferCount
    }
}
$rows | Export-Csv -Path 'target/benchmark.csv' -NoTypeInformation
$warm = $rows | Where-Object { $_.Elapsed -ge 6 }
$a = $warm[0]
$b = $warm[-1]
[PSCustomObject]@{
    SampleCount = $warm.Count
    DurationSeconds = $b.Elapsed - $a.Elapsed
    CpuPercent = 100 * ($b.CpuSeconds - $a.CpuSeconds) / (($b.Elapsed - $a.Elapsed) * $logical)
    WorkingSetMiB = ($warm | Measure-Object -Property WorkingSetMiB -Average).Average
    PrivateMiB = ($warm | Measure-Object -Property PrivateMiB -Average).Average
    PeakWorkingSetMiB = ($warm | Measure-Object -Property WorkingSetMiB -Maximum).Maximum
    ReadBytes = $b.ReadBytes - $a.ReadBytes
    WriteBytes = $b.WriteBytes - $a.WriteBytes
    OS = [Environment]::OSVersion.VersionString
    Cpu = (Get-CimInstance Win32_Processor).Name
    RAM = (Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory
} | Format-List
$proc.WaitForExit(12000)
