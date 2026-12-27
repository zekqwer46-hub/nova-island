#include "../nova-settings/settings.hpp"
#include "../nova-wayland/layer.hpp"
#include <QtNetwork>
#include <QtWidgets>
struct Spring {
  double x = 0, v = 0;
};
extern "C" bool spring(Spring *, double, double);
extern "C" const char *update_state(void *, const char *, double);
using Obj = QJsonObject;
struct Hit {
  QRectF r;
  QByteArray cmd;
  double value;
};
class Island : public QWidget {
  void *app;
  Obj st, c, track, note;
  QJsonArray items;
  QVector<Hit> hits;
  Spring w{92}, h{30}, gap, fade, hover;
  bool over = false, open = false, ru = false, eco = false, light = false;
  double scale = 1, phase = 0;
  int tab = 0, offset = 0;
  QTimer frame, tick;
  QElapsedTimer dt, paints;
  const bool profile = qEnvironmentVariableIsSet("NOVA_PROFILE");
  Spring reveal;
  QPointer<Preferences> prefs;
  QAction shortcut{"NOVA Island", this};
  QNetworkAccessManager *net = nullptr;
  QString url;
  QImage image;
  QColor tint;
  QColor fg, muted, accent, card, bg;
  QPainter *p = nullptr;
  QPointF cursorAt{-1, -1};
  QRegion maskRegion;
  QString L(QString r, QString en) { return ru ? r : en; }
  void decode(QByteArray data) {
    QBuffer b(&data);
    b.open(QIODevice::ReadOnly);
    QImageReader rd(&b);
    auto sz = rd.size();
    if (!sz.isValid() || sz.width() > 5000 || sz.height() > 5000)
      return;
    rd.setScaledSize({144, 144});
    image = rd.read();
    if (!image.isNull()) {
      tint = image.scaled(1, 1, Qt::IgnoreAspectRatio, Qt::SmoothTransformation)
                 .pixelColor(0, 0);
      tint.setHsv(qMax(0, tint.hsvHue()), qBound(65, tint.hsvSaturation(), 175),
                  light ? 135 : 252);
    }
    animate();
  }
  void cover(QString u) {
    if (url == u)
      return;
    url = u;
    reveal = {};
    image = {};
    tint = {};
    QUrl path(u);
    if (path.isLocalFile()) {
      QFile f(path.toLocalFile());
      if (QFileInfo(f).isFile() && f.size() < 6000000 &&
          f.open(QIODevice::ReadOnly))
        decode(f.readAll());
    } else if (path.scheme() == "https") {
      if (!net)
        net = new QNetworkAccessManager(this);
      QNetworkRequest req(path);
      req.setTransferTimeout(7000);
      req.setAttribute(QNetworkRequest::RedirectPolicyAttribute,
                       QNetworkRequest::SameOriginRedirectPolicy);
      auto reply = net->get(req);
      connect(reply, &QIODevice::readyRead, this, [reply] {
        if (reply->bytesAvailable() > 6000000)
          reply->abort();
      });
      connect(reply, &QNetworkReply::finished, this, [=, this] {
        if (u == url && reply->error() == QNetworkReply::NoError)
          decode(reply->readAll());
        reply->deleteLater();
      });
    }
  }
  void animate() {
    // A stopped timer accumulated idle time, not simulation time.
    double sec = frame.isActive() ? dt.nsecsElapsed() * 1e-9 : 0.;
    dt.restart();
    phase += sec;
    double t = sec * c["speed"].toDouble() / 100.;
    auto mode = st["mode"].toString();
    bool idle = mode == "idle", split = mode == "split",
         notice = mode == "notification";
    bool run = spring(&w,
                      open     ? 428
                      : notice ? 374
                      : idle   ? 92
                      : split  ? 284
                               : 240,
                      t);
    run |= spring(&h,
                  open     ? 326
                  : notice ? (note["actions"].toArray().isEmpty() ? 76 : 110)
                  : idle   ? 30
                           : 42,
                  t);
    run |= spring(&gap, split ? 50 : 0, t);
    run |= spring(&fade, open ? 1 : 0, t);
    if (!image.isNull())
      run |= spring(&reveal, 1, t);
    run |= spring(&hover, over ? 1 : 0, t);
    update();
    bool wave = track["playing"].toBool() && !eco && (!open || tab == 0) &&
                isVisible() &&
                (open || items.at(0).toObject()["kind"] == "media");
    if ((run || wave) && isVisible()) {
      int ms =
          eco ? 32 : qRound(1000. / qBound(60., screen()->refreshRate(), 120.));
      if (!frame.isActive() || frame.interval() != ms)
        frame.start(ms);
    } else
      frame.stop();
  }
  void send(QByteArray cmd = "", double v = 0) {
    auto prev = c;
    st =
        QJsonDocument::fromJson(update_state(app, cmd.constData(), v)).object();
    c = st["config"].toObject();
    track = st["track"].toObject();
    items = st["activities"].toArray();
    note = st["notice"].toObject();
    tab = st["tab"].toInt();
    ru = c["lang"] == "ru";
    open = st["mode"] == "expanded";
    light = c["theme"] == "light";
    eco = c["power"] == "eco" || st["game"].toBool();
    if (prev != c) {
      scale = c["scale"].toDouble() / 100.;
      configure(this, c);
      maskRegion = {};
      if (prev["shortcut"] != c["shortcut"] &&
          (!c["shortcut"].toString().isEmpty() || !prev.isEmpty())) {
        auto key = QKeySequence(c["shortcut"].toString());
        KGlobalAccel::self()->setShortcut(
            &shortcut,
            key.isEmpty() ? QList<QKeySequence>{} : QList<QKeySequence>{key},
            KGlobalAccel::NoAutoloading);
      }
    }
    cover(track["art"].toString());
    if (st["quit"].toBool()) {
      QTimer::singleShot(0, qApp, &QApplication::quit);
      return;
    }
    bool show = st["visible"].toBool();
    if (show != isVisible())
      setVisible(show);
    if (st["settings"].toBool()) {
      if (!prefs)
        prefs = new Preferences(c, [this](QByteArray data) { send(data); });
      prefs->show();
      prefs->raise();
      prefs->activateWindow();
    }
    auto ms = st["tick"].toInt();
    if (ms) {
      if (!tick.isActive() || tick.interval() != ms)
        tick.start(ms);
    } else
      tick.stop();
    if (cmd == "tab" || cmd == "toggle")
      offset = 0;
    animate();
  }
  void enterEvent(QEnterEvent *) override {
    over = true;
    animate();
  }
  void leaveEvent(QEvent *) override {
    over = false;
    cursorAt = {-1, -1};
    animate();
  }
  void mouseMoveEvent(QMouseEvent *e) override {
    cursorAt = e->position() / scale;
    update();
  }
  void mousePressEvent(QMouseEvent *e) override {
    if (e->button() == Qt::RightButton) {
      send("settings");
      return;
    }
    if (e->button() != Qt::LeftButton)
      return;
    auto pt = e->position() / scale;
    for (auto hit : hits)
      if (hit.r.contains(pt)) {
        if (hit.cmd == "page") {
          offset = qMax(0, offset + int(hit.value));
          update();
        } else
          send(hit.cmd, hit.cmd == "Seek" ? (pt.x() - hit.r.x()) / hit.r.width()
                                          : hit.value);
        return;
      }
    if (!open || pt.y() < 64)
      send("toggle");
  }
  void wheelEvent(QWheelEvent *e) override {
    if (c["audio"].toBool() && e->angleDelta().y())
      send(e->angleDelta().y() > 0 ? "vol+" : "vol-");
  }
  void box(QRectF r, double radius, QColor color) {
    p->setPen(Qt::NoPen);
    p->setBrush(color);
    p->drawRoundedRect(r, radius, radius);
  }
  void text(QRectF r, QString str, int size, QColor color, bool bold = false,
            bool center = false) {
    QFont f("Noto Sans");
    f.setPixelSize(size);
    f.setWeight(bold ? QFont::DemiBold : QFont::Normal);
    p->setFont(f);
    p->setPen(color);
    p->drawText(r,
                Qt::AlignVCenter | (center ? Qt::AlignHCenter : Qt::AlignLeft),
                QFontMetrics(f).elidedText(str.simplified(), Qt::ElideRight,
                                           int(r.width())));
  }
  void button(QRectF r, QString str, QByteArray cmd, double val = 0,
              bool active = false) {
    hits.append({r, cmd, val});
    box(r, qMin(14., r.height() / 2),
        active                 ? accent
        : r.contains(cursorAt) ? QColor(130, 150, 170, 85)
                               : card);
    text(r.adjusted(4, 0, -4, 0), str, 13,
         active ? QColor(light && open ? "white" : "#0b1514") : fg, true, true);
  }
  void line(QRectF r, double part) {
    box(r, 3, card);
    if (part > 0)
      box({r.x(), r.y(), r.width() * qMin(1., part), r.height()}, 3, accent);
  }
  void art(QRectF r) {
    if (image.isNull()) {
      box(r, 9, card);
      text(r, "♫", 19, accent, true, true);
      return;
    }
    p->save();
    QPainterPath path;
    path.addRoundedRect(r, 9, 9);
    p->setClipPath(path, Qt::IntersectClip);
    p->setOpacity(p->opacity() * qBound(0., reveal.x, 1.));
    p->drawImage(r, image);
    p->restore();
  }
  void wave(double x, double y) {
    for (int i = 0; i < 5; i++) {
      double a = 4 + 13 * std::abs(std::sin(phase * 5 + i * 0.88));
      box({x + i * 4, y - a / 2, 2.4, a}, 1.2, accent);
    }
  }
  QString tail(Obj item) {
    if (item["kind"] == "timer")
      return item["time"].toString();
    if (item["fps"].isDouble())
      return QString::number(item["fps"].toInt()) + " FPS";
    if (item["progress"].isDouble())
      return QString::number(item["progress"].toInt()) + "%";
    return item["kind"].toString();
  }
  void ring(QRectF r, double value) {
    p->setBrush(Qt::NoBrush);
    p->setPen(QPen(card, 3));
    p->drawEllipse(r);
    p->setPen(QPen(accent, 3, Qt::SolidLine, Qt::RoundCap));
    p->drawArc(r, 1440, -int(value * 5760));
  }
  void notification(double x, double y, double width) {
    auto icon = QIcon::fromTheme(note["icon"].toString(),
                                 QIcon::fromTheme("dialog-information"));
    icon.paint(p, QRect(x + 16, y + 18, 32, 32));
    auto title = note["title"].toString();
    text({x + 60, y + 10, width - 106, 24},
         title.isEmpty() ? note["app"].toString() : title, 14, fg, true);
    auto body =
        QTextDocumentFragment::fromHtml(note["body"].toString()).toPlainText();
    text({x + 60, y + 34, width - 80, 24},
         body.isEmpty() ? note["app"].toString() : body, 12, muted);
    button({x + width - 39, y + 12, 26, 26}, "×", "close");
    auto actions = note["actions"].toArray();
    for (int i = 0; i < actions.size(); i++) {
      double bw = (width - 32) / actions.size();
      button({x + 16 + i * bw, y + 65, bw - 5, 30},
             actions.at(i).toArray().at(1).toString(), "action", i);
    }
  }
  void compact(QRectF r) {
    auto m = st["mode"].toString();
    double x = r.x(), y = r.y(), cy = r.center().y();
    if (m == "idle" || open) {
      double mid = r.center().x();
      for (int i = -2; i <= 2; i++) {
        double a = 4 + (2 - abs(i)) * 4 + hover.x * 2;
        box({mid + i * 5 - 1.6, cy - a / 2, 3.2, a}, 2, i ? fg : accent);
      }
      return;
    }
    if (m == "notification") {
      notification(x, y, r.width());
      return;
    }
    auto o = items.at(0).toObject();
    auto kind = o["kind"].toString();
    if (kind == "media") {
      art({x + 7, cy - 14, 28, 28});
      if (!eco)
        wave(r.right() - 34, cy);
      else
        text({r.right() - 34, cy - 13, 30, 26}, "♫", 14, accent);
    } else {
      if (kind == "timer")
        ring({x + 13, cy - 10, 20, 20}, o["progress"].toDouble());
      else
        text({x + 7, cy - 14, 32, 28}, kind, 13, accent, true, true);
      text({r.right() - 82, cy - 14, 73, 28}, tail(o), 13, accent, true, true);
    }
    text({x + 44, cy - 14, r.width() - (kind == "media" ? 85 : 125), 28},
         o["name"].toString(), 13, fg, true);
    if (gap.x > 24) {
      auto two = items.at(1).toObject();
      text({r.right() + 8, cy - 17, 42, 34},
           two["kind"] == "media"   ? "♫"
           : two["kind"] == "timer" ? "+1"
                                    : two["kind"].toString(),
           14, accent, true, true);
    }
  }
  void paging(int total, int step) {
    if (offset >= total)
      offset = 0;
    if (total > step) {
      if (offset)
        button({302, 302, 40, 25}, "‹", "page", -step);
      if (offset + step < total)
        button({348, 302, 40, 25}, "›", "page", step);
    }
  }
  void home() {
    if (!note.isEmpty()) {
      notification(31, 107, 396);
      return;
    }
    bool music = c["music"].toBool() && !track["title"].toString().isEmpty();
    if (music) {
      art({37, 110, 66, 66});
      text({117, 115, 256, 26}, track["title"].toString(), 17, fg, true);
      text({117, 143, 256, 24}, track["artist"].toString(), 13, muted);
      if (track["playing"].toBool() && !eco)
        wave(389, 144);
      double len = track["len"].toDouble();
      if (len > 0) {
        line({39, 189, 380, 4}, track["pos"].toDouble() / len);
        if (track["seek"].toBool())
          hits.append({{39, 179, 380, 24}, "Seek", 0});
      }
      button({134, 208, 54, 38}, "◀◀", "Previous");
      button({195, 208, 68, 38}, track["playing"].toBool() ? "Ⅱ" : "▶",
             "PlayPause", 0, true);
      button({270, 208, 54, 38}, "▶▶", "Next");
    }
    auto list = items;
    for (int i = list.size() - 1; i >= 0; i--)
      if (list.at(i).toObject()["kind"] == "media")
        list.removeAt(i);
    if (!music && list.isEmpty()) {
      for (int i = -8; i <= 8; i++) {
        double a = 7 + 53 * std::exp(-i * i * .06) *
                           (.3 + .7 * std::abs(std::cos(i * .9)));
        QColor col = accent;
        col.setAlphaF(.95 - std::abs(i) * .08);
        box({226. + i * 9, 184 - a / 2, 6, a}, 3, col);
      }
      text({38, 227, 382, 24}, L("Нет активных событий", "No active events"),
           15, fg, true, true);
      text({38, 254, 382, 24},
           L("Запустите музыку или таймер", "Play music or start a timer"), 12,
           muted, false, true);
    }
    int step = music ? 1 : 4;
    paging(list.size(), step);
    for (int i = offset; i < qMin(int(list.size()), offset + step); i++) {
      auto a = list.at(i).toObject();
      double y = (music ? 255 : 108) + (i - offset) * 48;
      box({35, y, 388, 42}, 13, card);
      QString k = a["kind"].toString();
      if (k == "AI")
        k += " " + QString::number(a["count"].toInt());
      text({47, y, 50, 40}, k, 12, accent, true);
      QString name = a["name"].toString();
      if (a["rate"].isDouble())
        name +=
            QString(" · %1 MB/s").arg(a["rate"].toDouble() / 1e6, 0, 'f', 1);
      if (a["eta"].isDouble())
        name += " · " + QString::number(a["eta"].toInt()) + " s";
      text({99, y, 234, 40}, name, 13, fg, true);
      text({335, y, 80, 40}, tail(a), 13, accent, true, true);
      if (a["progress"].isDouble())
        line({49, y + 38, 358, 2},
             a["progress"].toDouble() / (k == "timer" ? 1 : 100));
    }
  }
  void timers() {
    button({35, 108, 87, 36}, L("Секунд.", "Count up"), "timer", 0);
    button({128, 108, 76, 36}, "+ 1 min", "timer", 60);
    button({210, 108, 78, 36}, "+ 5 min", "timer", 300);
    button({294, 108, 129, 36}, "Pomodoro 25", "timer", 1500, true);
    QJsonArray list;
    for (auto a : items)
      if (a.toObject()["kind"] == "timer")
        list.append(a);
    paging(list.size(), 3);
    for (int i = offset; i < qMin(int(list.size()), offset + 3); i++) {
      auto o = list.at(i).toObject();
      double y = 156 + (i - offset) * 48;
      ring({41, y + 7, 28, 28}, o["progress"].toDouble());
      text({81, y, 112, 42}, o["name"].toString(), 13, muted);
      text({197, y, 118, 42}, tail(o), 19, fg, true);
      button({323, y + 4, 44, 34}, o["paused"].toBool() ? "▶" : "Ⅱ", "pause",
             i);
      button({375, y + 4, 44, 34}, "×", "cancel", i);
    }
    if (list.isEmpty())
      text({39, 189, 380, 60}, L("Выберите длительность", "Choose a duration"),
           14, muted, false, true);
  }
  void graphs() {
    auto history = st["stats"].toArray();
    auto last = history.at(history.size() - 1).toObject();
    int i = 0;
    for (auto key : QStringList{"cpu", "ram", "net", "disk", "temp", "battery",
                                "gpu", "gpu_temp"}) {
      if (!last[key].isDouble())
        continue;
      bool io = key == "net" || key == "disk", temp = key.contains("temp");
      double x = 35 + (i % 2) * 198, y = 105 + (i / 2) * 55;
      i++;
      box({x, y, 190, 50}, 13, card);
      QString label = key == "net"        ? "↓ NET"
                      : key == "gpu_temp" ? "GPU °"
                                          : key.toUpper();
      if (ru) {
        if (key == "net")
          label = "↓ СЕТЬ";
        if (key == "disk")
          label = "ДИСК";
        if (key == "battery")
          label = "ЗАРЯД";
        if (key == "temp")
          label = "CPU °";
      }
      text({x + 10, y + 3, 67, 23}, label, 11, muted, true);
      QString value = QString::number(last[key].toDouble() / (io ? 1e6 : 1),
                                      'f', io ? 2 : 0) +
                      (io     ? " MB/s"
                       : temp ? " °C"
                              : "%");
      if (key == "battery" && last["minutes"].isDouble())
        value += " · " + QString::number(last["minutes"].toInt()) + "m";
      text({x + 79, y + 3, 108, 23}, value, 12, fg, true, true);
      double peak = io ? 1 : 100;
      for (auto a : history)
        peak = qMax(peak, a.toObject()[key].toDouble());
      QPainterPath path;
      for (int j = 0; j < history.size(); j++) {
        auto v = history.at(j).toObject()[key];
        if (!v.isDouble())
          continue;
        QPointF pt(x + 178 - (history.size() - 1 - j) * 3.5,
                   y + 43 - 15 * v.toDouble() / peak);
        if (path.elementCount() == 0)
          path.moveTo(pt);
        else
          path.lineTo(pt);
      }
      p->setPen(QPen(accent, 1.8));
      p->setBrush(Qt::NoBrush);
      p->drawPath(path);
    }
  }
  void controls() {
    if (c["audio"].toBool() &&
        !QStandardPaths::findExecutable("wpctl").isEmpty()) {
      button({35, 108, 89, 36}, "− 5%", "vol-");
      button({130, 108, 89, 36}, L("Звук", "Mute"), "mute");
      button({225, 108, 89, 36}, "+ 5%", "vol+");
      button({320, 108, 103, 36}, L("Микрофон", "Mic"), "mic");
      auto sinks = st["sinks"].toArray();
      if (!sinks.isEmpty()) {
        auto o = sinks.at(offset % sinks.size()).toArray();
        button({35, 151, 341, 33}, o.at(1).toString(), "sink", o.at(0).toInt());
        if (sinks.size() > 1)
          button({382, 151, 41, 33}, "›", "page", 1);
      }
    }
    if (!c["system"].toBool())
      return;
    button({35, 192, 87, 36}, "☀ −", "bright", -1);
    button({128, 192, 87, 36}, "☀ +", "bright", 1);
    if (!QStandardPaths::findExecutable("nmcli").isEmpty())
      button({221, 192, 96, 36}, "Wi-Fi", "wifi");
    if (!QStandardPaths::findExecutable("bluetoothctl").isEmpty())
      button({323, 192, 100, 36}, "Bluetooth", "bt");
    button({35, 235, 388, 36}, L("Не беспокоить", "Do not disturb"), "dnd", 0,
           st["dnd"].toBool());
    if (!QStandardPaths::findExecutable("powerprofilesctl").isEmpty()) {
      button({35, 278, 112, 36}, L("Экономия", "Eco"), "power-saver");
      button({153, 278, 110, 36}, L("Баланс", "Balanced"), "balanced");
      button({269, 278, 154, 36}, L("Максимум", "Performance"), "performance");
    }
  }
  void expanded() {
    text({40, 24, 124, 32}, "N O V A", 14, accent, true);
    button({292, 25, 40, 28}, "⚙", "settings");
    button({337, 25, 40, 28}, "⌄", "toggle");
    button({382, 25, 36, 28}, "⏻", "quit");
    QStringList labels{L("Обзор", "Overview"), L("Таймеры", "Timers"),
                       L("Система", "System"), L("Пульт", "Controls")};
    for (int i = 0; i < 4; i++) {
      if ((i == 1 && !c["timers"].toBool()) ||
          (i == 2 && !c["system"].toBool()) ||
          (i == 3 && !c["audio"].toBool() && !c["system"].toBool()))
        continue;
      button({35. + i * 98, 63, 94, 32}, labels[i], "tab", i, tab == i);
    }
    switch (tab) {
    case 0:
      home();
      break;
    case 1:
      timers();
      break;
    case 2:
      graphs();
      break;
    case 3:
      controls();
      break;
    }
  }
  void paintEvent(QPaintEvent *) override {
    if (profile) {
      if (paints.isValid())
        qInfo("paint %.3f", paints.nsecsElapsed() * 1e-6);
      paints.start();
    }
    QPainter painter(this);
    p = &painter;
    p->setRenderHints(QPainter::Antialiasing | QPainter::SmoothPixmapTransform);
    p->scale(scale, scale);
    hits.clear();
    double width = w.x + hover.x * 5, height = h.x + hover.x * 2;
    double top = c["bottom"].toBool() ? 340 - height : 12;
    QRectF r((458 - width) / 2, top, width - gap.x, height);
    double radius = qMin(height / 2, 34.);
    QPainterPath path;
    path.addRoundedRect(r, radius, radius);
    if (gap.x > 1)
      path.addRoundedRect({r.right() + gap.x * .16, top, gap.x * .84, height},
                          radius, radius);
    auto region = QRegion(QTransform::fromScale(scale, scale)
                              .map(path)
                              .toFillPolygon()
                              .toPolygon());
    if (region != maskRegion) {
      windowHandle()->setMask(region);
      KWindowEffects::enableBlurBehind(windowHandle(),
                                       c["blur"].toBool() && open, region);
      maskRegion = region;
    }
    auto colors = st["colors"].toArray();
    bool bright = open && light;
    fg = bright ? QColor(colors.at(1).toString()) : Qt::white;
    muted = bright ? QColor("#535965") : QColor("#adb2bf");
    accent = bright ? QColor(colors.at(3).toString())
                    : QColor(c["accent"].toString());
    if (tint.isValid() && tab == 0 && track["playing"].toBool())
      accent = tint;
    card = bright ? QColor(25, 35, 55, 18) : QColor(210, 225, 255, 24);
    bg = open ? QColor(colors.at(0).toString()) : QColor("#030305");
    bg.setAlphaF(open ? c["opacity"].toDouble() / 100. : 1.);
    for (int i = 12; i > 0; i -= 2) {
      p->setPen(QPen(QColor(0, 0, 0, 7), i));
      p->setBrush(Qt::NoBrush);
      p->drawPath(path.translated(0, 2));
    }
    p->fillPath(path, bg);
    p->setClipPath(path);
    if (open) {
      QLinearGradient grad(0, top, 0, top + 140);
      auto a = accent;
      a.setAlpha(23);
      grad.setColorAt(0, a);
      a.setAlpha(0);
      grad.setColorAt(1, a);
      p->fillPath(path, grad);
    }
    if (!open) {
      p->setOpacity(qBound(0., 1. - fade.x, 1.));
      compact(r);
    } else {
      p->setOpacity(qBound(0., fade.x, 1.));
      p->translate(0, top - 12 + 8 * (1 - fade.x));
      expanded();
    }
    p = nullptr;
  }

public:
  Island(void *ctx, int fd)
      : QWidget(nullptr,
                Qt::FramelessWindowHint | Qt::WindowDoesNotAcceptFocus),
        app(ctx) {
    setAttribute(Qt::WA_TranslucentBackground);
    setAttribute(Qt::WA_ShowWithoutActivating);
    setMouseTracking(true);
    setCursor(Qt::PointingHandCursor);
    shortcut.setObjectName("toggle");
    connect(&shortcut, &QAction::triggered, this, [this] { send("toggle"); });
    auto notifier = new QSocketNotifier(fd, QSocketNotifier::Read, this);
    connect(notifier, &QSocketNotifier::activated, this, [this] { send(); });
    connect(qApp, &QGuiApplication::screenRemoved, this,
            [this] { configure(this, c); });
    connect(qApp, &QGuiApplication::screenAdded, this,
            [this] { configure(this, c); });
    frame.setTimerType(Qt::PreciseTimer);
    connect(&frame, &QTimer::timeout, this, [this] { animate(); });
    connect(&tick, &QTimer::timeout, this, [this] { send(); });
    dt.start();
    send();
  }
};
extern "C" int ui_run(void *ctx, int fd) {
  int argc = 1;
  char name[] = "nova-island";
  char *argv[] = {name, nullptr};
  QApplication a(argc, argv);
  a.setQuitOnLastWindowClosed(false);
  a.setDesktopFileName("nova-island");
  if (!a.platformName().startsWith("wayland"))
    return 2;
  Island w(ctx, fd);
  return a.exec();
}
