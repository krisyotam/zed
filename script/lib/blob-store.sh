source "$(dirname "${BASH_SOURCE[0]}")/pq-curl.sh"

function upload_to_blob_store_with_acl
{
    bucket_name="$1"
    file_to_upload="$2"
    blob_store_key="$3"
    acl="$4"

    # Import credentials inside curl to keep secrets off process command lines.
    pq_curl --fail --silent --show-error -X PUT -T "$file_to_upload" \
        --aws-sigv4 'aws:amz:nyc3:s3' \
        --variable '%DIGITALOCEAN_SPACES_ACCESS_KEY' \
        --variable '%DIGITALOCEAN_SPACES_SECRET_KEY' \
        --expand-user '{{DIGITALOCEAN_SPACES_ACCESS_KEY}}:{{DIGITALOCEAN_SPACES_SECRET_KEY}}' \
        -H "Content-Type: application/octet-stream" \
        -H "x-amz-storage-class:STANDARD" \
        -H "$acl" \
        "https://${bucket_name}.nyc3.digitaloceanspaces.com/${blob_store_key}"
}

function upload_to_blob_store_public
{
    upload_to_blob_store_with_acl "$1" "$2" "$3" "x-amz-acl:public-read"
}

function upload_to_blob_store
{
    upload_to_blob_store_with_acl "$1" "$2" "$3" "x-amz-acl:private"
}
