function report() {
    const w = workspace.activeWindow;
    const steam = !!w && /^steam_app_\d+$/i.test(String(w.resourceClass));
    callDBus("org.novaisland.Panel", "/Panel", "org.novaisland.Panel",
             "WindowState", !!w && w.fullScreen, steam);
}
function observe(window) {
    window.fullScreenChanged.connect(report);
}
workspace.windowList().forEach(observe);
workspace.windowAdded.connect(observe);
workspace.windowActivated.connect(report);
report();
