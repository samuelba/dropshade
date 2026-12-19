#!/bin/sh
# Signs a draft release with the release key, which stays on this machine, and publishes it:
#
#   scripts/sign-release.sh v0.13.0
#
# CI builds the files and attaches them to the draft. This script downloads them, checks that
# the tag is on main and that install.sh is the tagged one, and adds the source tarball
# dropshade-<version>.tar.gz, made from the tag with git archive. Then it writes SHA256SUMS over
# every file, signs it as SHA256SUMS.minisig (trusted comment "dropshade <version>"), uploads
# them and publishes the release. Dropshade's updater accepts only releases signed this way.
#
# For distribution packages, which check PGP signatures (an AUR PKGBUILD's validpgpkeys), it
# also signs the tarballs and SHA256SUMS with the repository key, as <file>.sig.
# Then scripts/publish-repo.sh signs the apt and dnf repositories CI builds for the release.
#
# Needs gh (logged in), git, sha256sum, minisign or rsign (rsign2), and gpg and gpgv with the
# repository key (packaging/repo/dropshade.asc, or the one $DROPSHADE_REPO_KEY names). The
# minisign key is read from $DROPSHADE_SIGNING_KEY, or else ~/.minisign/dropshade.key. rsign asks
# for the key's password; set DROPSHADE_SIGNING_PASSWORDLESS=1 for a key without one.
set -eu

repo="samuelba/dropshade"
root="$(cd "$(dirname "$0")/.." && pwd)"
public_key="$root/packaging/minisign.pub"
repo_public_key="$root/packaging/repo/dropshade.asc"
key="${DROPSHADE_SIGNING_KEY:-$HOME/.minisign/dropshade.key}"

die() {
    printf 'sign-release: %s\n' "$*" >&2
    exit 1
}
has() { command -v "$1" >/dev/null 2>&1; }

[ $# -eq 1 ] || die "usage: sign-release.sh <tag>, e.g. v0.13.0"
version="${1#v}"
tag="v$version"
source_tarball="dropshade-$version.tar.gz"
[ -f "$key" ] || die "no secret key at $key"
for tool in gh git gpg gpgv; do
    has "$tool" || die "needs $tool"
done
has minisign || has rsign || die "needs minisign or rsign"
[ -f "$repo_public_key" ] || die "no repository key at packaging/repo/dropshade.asc"
pgp_key="${DROPSHADE_REPO_KEY:-$(gpg --show-keys --with-colons "$repo_public_key" | awk -F: '$1 == "fpr" { print $10; exit }')}"

[ "$(gh release view "$tag" --repo "$repo" --json isDraft --jq .isDraft)" = true ] ||
    die "$tag is not a draft release"

git -C "$root" fetch --quiet origin main "refs/tags/$tag:refs/tags/$tag"
git -C "$root" merge-base --is-ancestor "$tag" FETCH_HEAD ||
    die "$tag is not on origin/main"

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
trap 'exit 130' INT TERM

gh release download "$tag" --repo "$repo" --dir "$work"
# Left over from an earlier run that stopped before publishing.
rm -f -- "$work/SHA256SUMS" "$work/SHA256SUMS.minisig" "$work/$source_tarball" "$work"/*.sig
git -C "$root" show "$tag:scripts/install.sh" | cmp -s - "$work/install.sh" ||
    die "the release's install.sh is not the one in $tag"
git -C "$root" archive --format=tar.gz --prefix="dropshade-$version/" \
    --output="$work/$source_tarball" "$tag"

(cd "$work" && sha256sum -- * >SHA256SUMS)
cat "$work/SHA256SUMS"
printf 'Sign and publish %s with these files? [y/N] ' "$tag"
read -r answer
[ "$answer" = y ] || die "nothing was signed"

comment="dropshade $version"
if has minisign; then
    minisign -S -s "$key" -m "$work/SHA256SUMS" -t "$comment"
    minisign -V -p "$public_key" -m "$work/SHA256SUMS"
else
    rsign sign ${DROPSHADE_SIGNING_PASSWORDLESS:+-W} -s "$key" -t "$comment" -x "$work/SHA256SUMS.minisig" "$work/SHA256SUMS"
    rsign verify -p "$public_key" -x "$work/SHA256SUMS.minisig" "$work/SHA256SUMS"
fi

keyring="$work/.keyring.gpg"
gpg --dearmor <"$repo_public_key" >"$keyring"
for file in "$work"/dropshade-"$version"-*-linux.tar.gz "$work/$source_tarball" "$work/SHA256SUMS"; do
    [ -f "$file" ] || die "missing $(basename "$file")"
    gpg --yes --quiet --local-user "$pgp_key" --digest-algo SHA512 --detach-sign --output "$file.sig" "$file"
    # Signed by the key packaging/repo/dropshade.asc ships, not just any key gpg has.
    gpgv --quiet --keyring "$keyring" "$file.sig" "$file" 2>/dev/null ||
        die "$(basename "$file").sig is not signed by packaging/repo/dropshade.asc"
done

gh release upload "$tag" "$work/SHA256SUMS" "$work/SHA256SUMS.minisig" "$work/$source_tarball" \
    "$work"/*.sig --clobber --repo "$repo"
gh release edit "$tag" --draft=false --latest --repo "$repo"
printf 'Published %s.\n' "$tag"

# Publishing started the Repository workflow; sign what it builds and deploy it.
"$root/scripts/publish-repo.sh" "$tag" ||
    die "the release is published, but the apt and dnf repositories are not; retry with: scripts/publish-repo.sh $tag"
