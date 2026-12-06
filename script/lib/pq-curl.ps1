function Invoke-PqCurl {
    param([Parameter(Mandatory)][string[]]$Arguments)

    $version = (& curl.exe --disable --version) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $version -notmatch ' OpenSSL/(?:3\.(?:[5-9]|[1-9][0-9])\.|[4-9]\.)') {
        throw 'curl.exe with OpenSSL 3.5+ and X25519MLKEM768 support is required'
    }
    & curl.exe --disable --tlsv1.3 --tls-max 1.3 --curves X25519MLKEM768 `
        --ca-native --proxy-ca-native --proto '=https' --proto-redir '=https' @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "curl.exe failed with exit code $LASTEXITCODE; TLS 1.3 and hybrid key exchange are required"
    }
}
