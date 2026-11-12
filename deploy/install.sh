#!/bin/sh
# Install or update the Oddly Software website on a Debian machine. Run as root from the
# repository root after building:
#
#   cargo build --release
#   sudo deploy/install.sh
#
# Creates the oddly-website system user and its directories, installs the binary and the
# systemd unit, keeps any existing configuration, and restarts the service.
set -eu

BIN=target/release/oddly-website
if [ "$(id -u)" -ne 0 ]; then
  echo "run as root: sudo deploy/install.sh" >&2
  exit 1
fi
if [ ! -x "$BIN" ]; then
  echo "$BIN not found: run cargo build --release first" >&2
  exit 1
fi

if ! id oddly-website >/dev/null 2>&1; then
  adduser --system --group --no-create-home --home /var/lib/oddly-website oddly-website
fi
install -d -m 0750 -o root -g oddly-website /etc/oddly-website
install -d -m 0750 -o oddly-website -g oddly-website /var/lib/oddly-website

if [ ! -f /etc/oddly-website/config.toml ]; then
  install -m 0640 -o root -g oddly-website deploy/config.example.toml /etc/oddly-website/config.toml
  echo "wrote /etc/oddly-website/config.toml: check listen and site_url"
fi
if [ ! -f /etc/oddly-website/secrets.env ]; then
  install -m 0600 -o oddly-website -g oddly-website /dev/null /etc/oddly-website/secrets.env
fi

install -m 0755 "$BIN" /usr/local/bin/oddly-website
/usr/local/bin/oddly-website check --config /etc/oddly-website/config.toml
install -m 0644 deploy/oddly-website.service /etc/systemd/system/oddly-website.service
systemctl daemon-reload
systemctl enable oddly-website.service >/dev/null
systemctl restart oddly-website.service
sleep 1
systemctl --no-pager --lines=5 status oddly-website.service
