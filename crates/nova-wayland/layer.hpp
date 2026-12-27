#include <KGlobalAccel>
#include <KWindowEffects>
#include <LayerShellQt/Window>
using Layer = LayerShellQt::Window;
static void configure(QWidget *w, const QJsonObject &c) {
  w->winId();
  auto win = w->windowHandle();
  auto layer = Layer::get(win);
  layer->setScope("nova-island");
  layer->setLayer(Layer::LayerTop);
  layer->setKeyboardInteractivity(Layer::KeyboardInteractivityNone);
  layer->setExclusiveZone(0);
  layer->setActivateOnShow(false);
  auto screen = qApp->primaryScreen();
  for (auto *s : qApp->screens())
    if (s->name() == c["screen"].toString())
      screen = s;
  layer->setScreen(screen);
  bool bottom = c["bottom"].toBool();
  int pad = c["margin"].toInt();
  layer->setAnchors(bottom ? Layer::AnchorBottom : Layer::AnchorTop);
  layer->setMargins({0, bottom ? 0 : pad, 0, bottom ? pad : 0});
  w->setFixedSize(QSize(458, 354) * (c["scale"].toDouble() / 100));
  layer->setDesiredSize(w->size());
}
