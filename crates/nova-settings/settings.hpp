#include <QtWidgets>

class Preferences : public QDialog {
public:
  Preferences(QJsonObject c, std::function<void(QByteArray)> save) {
    setAttribute(Qt::WA_DeleteOnClose);
    setWindowTitle("NOVA Island");
    bool ru = c["lang"] == "ru";
    auto L = [ru](QString r, QString e) { return ru ? r : e; };
    setMinimumWidth(480);
    auto layout = new QVBoxLayout(this);
    layout->setContentsMargins(22, 20, 22, 18);
    layout->setSpacing(15);
    auto title = new QLabel("N O V A    /    " + L("Настройки", "Preferences"));
    title->setStyleSheet("font-weight:700;font-size:18px");
    layout->addWidget(title);
    auto tabs = new QTabWidget;
    layout->addWidget(tabs);
    auto reads = std::make_shared<QMap<QString, std::function<QJsonValue()>>>();
    auto page = [&](QString title) {
      auto w = new QWidget;
      tabs->addTab(w, title);
      auto f = new QFormLayout(w);
      f->setContentsMargins(20, 18, 20, 18);
      f->setVerticalSpacing(12);
      return f;
    };
    auto f = page(L("Вид", "Appearance"));
    auto check = [&](QString k, QString name) {
      auto w = new QCheckBox(name);
      w->setChecked(c[k].toBool());
      f->addRow(w);
      (*reads)[k] = [w] { return w->isChecked(); };
    };
    auto range = [&](QString k, QString n, int a, int b) {
      auto w = new QSpinBox;
      w->setRange(a, b);
      w->setValue(c[k].toInt());
      f->addRow(n, w);
      (*reads)[k] = [w] { return w->value(); };
    };
    auto choice = [&](QString k, QString n, QStringList values,
                      QStringList names) {
      auto w = new QComboBox;
      w->addItems(names);
      w->setCurrentIndex(qMax(0, values.indexOf(c[k].toString())));
      f->addRow(n, w);
      (*reads)[k] = [w, values] { return values.value(w->currentIndex()); };
    };
    choice("lang", L("Язык", "Language"), {"ru", "en"}, {"Русский", "English"});
    choice("theme", L("Тема", "Theme"), {"dark", "light"},
           {L("Тёмная", "Dark"), L("Светлая", "Light")});
    auto color = new QPushButton(c["accent"].toString());
    f->addRow(L("Акцент", "Accent"), color);
    connect(color, &QPushButton::clicked, this, [=, this] {
      auto v = QColorDialog::getColor(QColor(color->text()), this);
      if (v.isValid())
        color->setText(v.name());
    });
    (*reads)["accent"] = [color] { return color->text(); };
    range("scale", L("Размер, %", "Size, %"), 70, 160);
    range("opacity", L("Непрозрачность, %", "Opacity, %"), 50, 100);
    range("speed", L("Скорость анимаций, %", "Motion speed, %"), 40, 200);
    check("blur", L("Размытие KWin", "KWin blur"));
    QStringList screens = {""};
    for (auto s : qApp->screens())
      screens << s->name();
    auto names = screens;
    names[0] = L("Основной", "Primary");
    choice("screen", L("Монитор", "Monitor"), screens, names);
    range("margin", L("Отступ, px", "Margin, px"), 0, 300);
    check("bottom", L("У нижнего края", "Bottom edge"));
    f = page(L("Модули", "Modules"));
    check("music", L("Медиаплееры", "Media players"));
    check("system", L("Мониторинг и управление", "System and controls"));
    check("audio", L("Звук и микрофон", "Audio and microphone"));
    check("timers", L("Таймеры", "Timers"));
    check("downloads", L("Загрузки через IPC", "Downloads via IPC"));
    check("agents", L("ИИ-агенты через IPC", "AI agents via IPC"));
    check("gaming", L("Игровой режим", "Game mode"));
    check("notifications",
          L("Показывать уведомления Plasma", "Mirror Plasma notifications"));
    check("private",
          L("Скрывать текст и действия", "Hide message text and actions"));
    f = page(L("Система", "System"));
    choice("power", L("Режим", "Power mode"),
           {"eco", "balanced", "performance"},
           {L("Экономия", "Eco"), L("Баланс", "Balanced"),
            L("Производительность", "Performance")});
    auto key = new QKeySequenceEdit(QKeySequence(c["shortcut"].toString()));
    key->setMaximumSequenceLength(1);
    key->setClearButtonEnabled(true);
    f->addRow(L("Открыть островок", "Toggle island"), key);
    (*reads)["shortcut"] = [key] { return key->keySequence().toString(); };
    check("autostart", L("Запускать при входе", "Launch at login"));
    auto get = [reads] {
      QJsonObject result;
      for (auto i = reads->begin(); i != reads->end(); ++i)
        result[i.key()] = i.value()();
      return QJsonDocument(result).toJson();
    };
    auto imp = new QPushButton(L("Импорт и применение…", "Import and apply…"));
    auto exp = new QPushButton(L("Экспорт…", "Export…"));
    f->addRow(imp, exp);
    connect(exp, &QPushButton::clicked, this, [=, this] {
      auto path = QFileDialog::getSaveFileName(this, "Export", "nova.json",
                                               "JSON (*.json)");
      if (path.isEmpty())
        return;
      QSaveFile out(path);
      if (!out.open(QIODevice::WriteOnly) || out.write(get()) < 0 ||
          !out.commit())
        QMessageBox::warning(this, "NOVA", out.errorString());
    });
    connect(imp, &QPushButton::clicked, this, [=, this] {
      QFile in(
          QFileDialog::getOpenFileName(this, "Import", {}, "JSON (*.json)"));
      if (!in.open(QIODevice::ReadOnly))
        return;
      auto data = in.read(65537).trimmed();
      if (!data.startsWith('{') || data.size() > 65536) {
        QMessageBox::warning(this, "NOVA", "Invalid JSON");
        return;
      }
      save(data);
      accept();
    });
    auto buttons =
        new QDialogButtonBox(QDialogButtonBox::Save | QDialogButtonBox::Cancel);
    buttons->button(QDialogButtonBox::Save)->setText(L("Сохранить", "Save"));
    buttons->button(QDialogButtonBox::Cancel)->setText(L("Отмена", "Cancel"));
    layout->addWidget(buttons);
    connect(buttons, &QDialogButtonBox::accepted, this, [=, this] {
      save(get());
      accept();
    });
    connect(buttons, &QDialogButtonBox::rejected, this, &QDialog::reject);
  }
};
