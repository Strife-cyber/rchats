# Number of clients
$clientCount = 10
$baseMessage = "Hello World"
$binaryPath = "C:\Users\dunam\RustroverProjects\chats\target\release\client.exe"

for ($i = 1; $i -le $clientCount; $i++) {
    $clientNum = $i
    Start-Job -ScriptBlock {
        param($num, $msg, $bin)

        # Run client once (it handles sending messages internally)
        & $bin "$msg from client $num"
    } -ArgumentList $clientNum, $baseMessage, $binaryPath
}

Write-Host "Spawned $clientCount clients. Each will send messages every minute (handled by Rust)."
