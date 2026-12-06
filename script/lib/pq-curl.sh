# curl's group option requires a backend that implements it. Do not accept a
# backend that ignores the option, or a curlrc that changes the TLS policy.
require_pq_curl() {
    pq_curl_version=$(command curl --disable --version) || return
    case "$pq_curl_version" in
        *" OpenSSL/3."[5-9].*|*" OpenSSL/3."[1-9][0-9].*|*" OpenSSL/"[4-9].*) ;;
        *) echo "curl with OpenSSL 3.5+ and X25519MLKEM768 support is required" >&2; return 1 ;;
    esac
    if [ "$(uname -s)" = Darwin ]; then
        case "$pq_curl_version" in
            *AppleSecTrust*) ;;
            *) echo "curl with AppleSecTrust is required to preserve macOS trust" >&2; return 1 ;;
        esac
    fi
}

pq_curl() {
    require_pq_curl || return
    command curl --disable --tlsv1.3 --tls-max 1.3 --curves X25519MLKEM768 \
        --ca-native --proxy-ca-native --proto '=https' --proto-redir '=https' "$@"
}
