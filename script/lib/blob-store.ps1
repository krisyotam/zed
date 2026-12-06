. "$PSScriptRoot/pq-curl.ps1"

function UploadToBlobStoreWithACL {
    param (
        [string]$BucketName,
        [string]$FileToUpload,
        [string]$BlobStoreKey,
        [string]$ACL
    )

    # Preserve the release helper's existing public ACL behavior.
    $ACL = "public-read"
    $Uri = "https://${BucketName}.nyc3.digitaloceanspaces.com/${BlobStoreKey}"
    Invoke-PqCurl -Arguments @(
        '--fail', '--silent', '--show-error', '--request', 'PUT',
        '--upload-file', $FileToUpload,
        '--aws-sigv4', 'aws:amz:nyc3:s3',
        '--variable', '%DIGITALOCEAN_SPACES_ACCESS_KEY',
        '--variable', '%DIGITALOCEAN_SPACES_SECRET_KEY',
        '--expand-user', '{{DIGITALOCEAN_SPACES_ACCESS_KEY}}:{{DIGITALOCEAN_SPACES_SECRET_KEY}}',
        '--header', 'Content-Type: application/octet-stream',
        '--header', 'x-amz-storage-class:STANDARD',
        '--header', "x-amz-acl:${ACL}",
        $Uri
    )
    Write-Host "Successfully uploaded $FileToUpload to $Uri" -ForegroundColor Green
}

function UploadToBlobStorePublic {
    param (
        [string]$BucketName,
        [string]$FileToUpload,
        [string]$BlobStoreKey
    )

    UploadToBlobStoreWithACL -BucketName $BucketName -FileToUpload $FileToUpload -BlobStoreKey $BlobStoreKey -ACL "public-read"
}

function UploadToBlobStore {
    param (
        [string]$BucketName,
        [string]$FileToUpload,
        [string]$BlobStoreKey
    )

    UploadToBlobStoreWithACL -BucketName $BucketName -FileToUpload $FileToUpload -BlobStoreKey $BlobStoreKey -ACL "private"
}
