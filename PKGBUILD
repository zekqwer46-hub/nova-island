pkgname=nova-island-git
pkgver=0.1.0.r1
pkgrel=1
pkgdesc='Native Wayland island for KDE Plasma 6'
arch=('x86_64')
url='https://github.com/zekqwer46-hub/nova-island'
license=('MIT')
depends=('qt6-base' 'qt6-svg' 'layer-shell-qt' 'kwindowsystem' 'kglobalaccel' 'gcc-libs' 'glibc')
makedepends=('cargo' 'git' 'pkgconf')
optdepends=('wireplumber: audio controls' 'bluez-utils: Bluetooth' 'networkmanager: Wi-Fi'
            'power-profiles-daemon: power profiles' 'powerdevil: screen brightness'
            'gamemode: game detection')
provides=('nova-island')
conflicts=('nova-island')
source=("nova-island::git+$url.git")
sha256sums=('SKIP')
options=('!debug' '!lto')

pkgver() {
  cd nova-island
  printf '0.1.0.r%s.g%s' "$(git rev-list --count HEAD)" "$(git rev-parse --short HEAD)"
}

build() {
  cd nova-island
  cargo build --locked --release
}

check() {
  cd nova-island
  cargo test --locked --workspace
}

package() {
  cd nova-island
  install -Dm755 "${CARGO_TARGET_DIR:-target}/release/nova-island" "$pkgdir/usr/bin/nova-island"
  install -Dm644 packaging/nova-island.desktop -t "$pkgdir/usr/share/applications"
  install -Dm644 packaging/nova-island.svg -t "$pkgdir/usr/share/icons/hicolor/scalable/apps"
  install -Dm644 LICENSE -t "$pkgdir/usr/share/licenses/$pkgname"
  install -Dm644 README.md API.md TESTING.md -t "$pkgdir/usr/share/doc/$pkgname"
  cp -r kwin "$pkgdir/usr/share/doc/$pkgname/"
}
