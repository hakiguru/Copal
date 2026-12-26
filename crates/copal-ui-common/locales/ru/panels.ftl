# Панели обеих программ: шаги, инструменты, вкладки настроек, список объектов, строка состояния,
# настройки и история печати. Консоль внизу остаётся английской.

# Свёрнутые окна инструментов.
panels-hide-hotkey = Скрыть ({ $key })

# Выбор принтера и смолы (верхняя полоса и инструменты).
panels-add-a-new-printer = Добавить принтер
panels-choose-a-printer = Выбрать принтер
panels-add-a-new-resin = Добавить смолу
panels-choose-a-resin = Выбрать смолу
panels-experimental-name = { $name }  (экспериментальный)
panels-add-a-new-printer-item = Добавить принтер…
panels-opens-the-print-tab = Открывает вкладку «Печать», где добавляют принтеры
panels-no-settings-for-this-printer = Нет настроек для этого принтера:
panels-add-a-new-resin-item = Добавить смолу…
panels-opens-the-resin-tab = Открывает вкладку «Смола», где добавляют смолы

# Инструменты шага «Раскладка». `key` — клавиша действия из раскладки клавиш.
panels-import-models = Импортировать модели…
panels-import-models-hint = STL, OBJ или 3MF ({ $key }). Файлы можно также перетащить в окно.
panels-add-test-cube = Добавить тестовый куб
panels-add-test-cube-hint = Куб 20 mm, удобен для первой пробной печати
panels-open-from-print-history = Открыть из истории печати…
panels-open-from-print-history-hint = Каждая экспортированная модель с её поддержками и настройками, готовая к открытию ({ $key })
panels-transform = Преобразование
panels-move = Перемещение
panels-rotate = Поворот
panels-scale = Масштаб
panels-gizmo-hint = { $key } — тяните ручки в 3D-виде. Ctrl — привязка. Клавиши меняются в «Горячих клавишах» (F1).
panels-drag-a-model-to-move-it = Перетащите модель, чтобы подвинуть её на столе. Стрелки сдвигают её по шагам.
panels-on-plate = На стол
panels-on-plate-hint = { $key }. Опустить модель на стол
panels-center = По центру
panels-center-hint = { $key }. Переместить модель в середину стола
panels-auto-orient = Автоориентация
panels-auto-orient-hint = { $key }. Повернуть модель лучшей стороной вверх для печати: наклон по двум осям, небольшие слои, которые растут медленно, мало нависаний, устойчиво на поддержках. Больше вариантов в «Подготовке».
panels-reset-rotation = Сбросить поворот
panels-reset-rotation-hint = { $key }. Вернуть модели поворот, как при импорте
panels-reset-all = Сбросить всё
panels-reset-all-hint = Поворот и размер, как при импорте
panels-mirror-x = Отразить по X
panels-mirror-x-hint = Alt+X
panels-mirror-y = Отразить по Y
panels-mirror-y-hint = Alt+Y
panels-mirror-z = Отразить по Z
panels-mirror-z-hint = Alt+Z
panels-duplicate = Дублировать
panels-duplicate-hint = { $key }. Копия на свободном месте стола
panels-delete-hint = Delete или X
panels-plate = Стол
panels-arrange-all = Расставить все
panels-arrange-all-hint = { $key }. Расставить все модели ровными рядами
panels-undo-hint = Ctrl+Z
panels-redo-hint = Ctrl+Shift+Z
panels-outside-the-build-volume = За пределами объёма печати: { $names }. Расставьте, подвиньте или измените их размер перед экспортом.
panels-objects = Объекты

# Инструменты шага «Экспорт».
panels-slice = Нарезка
panels-height = Высота
panels-print-time = Время печати
panels-cancel-esc = Отмена (Esc)
panels-slice-export = Нарезать и экспортировать…
panels-slice-export-hint = Ctrl+E
panels-saved-line = Сохранено: { $name } — слоёв: { $layers }, { $ml } ml, ≈ { $time }
panels-preview = Предпросмотр
panels-show-3d-view = Показать 3D-вид
panels-show-layers = Показать слои
panels-print-history = История печати
panels-every-export-is-saved-here = Каждый экспорт сохраняется здесь с копией проекта.
panels-history-item-hint = { $date } · слоёв: { $layers } · { $time }
panels-open-history = Открыть историю…

# Список объектов.
panels-no-objects-yet = Объектов пока нет
panels-scene-item = { $name }   ·  { $tris } треуг.

# Личные пресеты одного вида.
panels-exposure-presets = Пресеты экспозиции
panels-motion-presets = Пресеты движения
panels-layout-presets = Пресеты раскладки
panels-supports-presets = Пресеты поддержек
panels-hollow-presets = Пресеты опустошения
panels-load-ellipsis = Загрузить…
panels-delete-ellipsis = Удалить…
panels-nothing-saved-yet = Пока ничего не сохранено

# Вкладка «Смола».
panels-layers-and-exposure = Слои и экспозиция
panels-layer-height = Высота слоя
panels-thickness-of-one-layer = Толщина одного слоя
panels-exposure = Экспозиция
panels-uv-time-for-normal-layers = Время УФ для обычных слоёв
panels-bottom-layers = Нижние слои
panels-bottom-layers-hint = Первые слои, экспонируются дольше, чтобы печать прилипла к столу
panels-bottom-exposure = Экспозиция нижних слоёв
panels-uv-time-for-bottom-layers = Время УФ для нижних слоёв
panels-transition-layers = Переходные слои
panels-transition-layers-hint = Слои между нижними и обычными, экспозиция убывает по шагам
panels-light-power = Яркость подсветки
panels-uv-pwm = УФ ШИМ, 0–255
panels-exposure-depends-on-your-bottle = Экспозиция зависит от вашей бутылки, её цвета и температуры в комнате. Сохраните то, что работает, как свою смолу.
panels-price = Цена

# Цена смолы.
panels-price-hint = Сколько стоит бутылка за килограмм или за литр. 0 = неизвестно.
panels-per = за
panels-price-of-a-kilogram = Цена за килограмм
panels-litre = литр
panels-price-of-a-litre = Цена за литр
panels-density = Плотность
panels-density-hint = Граммов на миллилитр, для расчёта веса. Большинство смол — 1.05 – 1.25.

# Вкладка «Печать».
panels-anti-aliasing = Сглаживание
panels-bottom-layers-lift-and-retract = Нижние слои: подъём и опускание
panels-normal-layers-lift-and-retract = Обычные слои: подъём и опускание
panels-stage-1 = ступень 1
panels-stage-2 = ступень 2
panels-lift = Подъём
panels-lift-speed = Скорость подъёма
panels-retract = Опускание
panels-retract-speed = Скорость опускания
panels-two-stage-moves = Движение в две ступени: первая медленная, чтобы отделять мягко. Ступень 2 = 0 отключает это.
panels-wait-after-exposure = Пауза после экспозиции
panels-pause-before-the-plate-lifts = Пауза перед подъёмом стола
panels-wait-after-retract = Пауза после опускания
panels-pause-before-the-next-exposure = Пауза перед следующей экспозицией, даёт смоле успокоиться
panels-printer-screen = { $w } × { $h } px, пиксель { $pw } × { $ph } µm
panels-build-volume-line = Объём печати { $x } × { $y } × { $z } mm
panels-file-line = Файл .{ $format } { $version }
panels-source-line = Источник: { $source }

# Вкладка «Раскладка».
panels-moving-models = Перемещение моделей
panels-keep-models-on-the-plate = Держать модели на столе
panels-keep-models-on-the-plate-hint = После поворота или масштабирования модель, стоявшая на столе, остаётся на нём
panels-spacing = Расстояние
panels-spacing-hint = Зазор между моделями при расстановке и новом импорте
panels-move-snap = Шаг перемещения
panels-move-snap-hint = Шаг при зажатой Ctrl во время перемещения
panels-rotate-snap = Шаг поворота
panels-rotate-snap-hint = Шаг при зажатой Ctrl во время поворота
panels-scale-snap = Шаг масштаба
panels-scale-snap-hint = Шаг при зажатой Ctrl во время масштабирования
panels-handles = Ручки
panels-gizmo-size = Размер ручек

# Вкладка «Поддержки». Уровни и виды основы берутся из prep.ftl.
panels-used-by-automatic-and-manual-supports = Используется автоматическими и ручными поддержками. Угол нависания также красит грани, которым они нужны.
panels-level = Уровень
panels-shape = Форма
panels-round-tip = Круглый кончик
panels-round-tip-hint = Шарик: самый маленький след, отходит чисто
panels-flat-tip = Плоский кончик
panels-flat-tip-hint = Конус с плоским торцом: больше контакт, больше след
panels-tip-diameter = Диаметр кончика
panels-tip-diameter-hint = Диаметр кончика там, где он касается модели
panels-tip-length = Длина кончика
panels-tip-length-hint = Длина тонкого конуса наверху
panels-tip-depth = Глубина кончика
panels-tip-depth-hint = Насколько глубоко кончик входит в модель. 0: только касается
panels-break-point = Место излома
panels-break-point-hint = Перетянуть кончик на таком расстоянии от модели, чтобы он отламывался там. 0: без перетяжки
panels-diameter = Диаметр
panels-diameter-hint = Толщина тела поддержки наверху
panels-body-at-the-foot = Тело у ножки
panels-body-at-the-foot-hint = Толщина тела там, где оно стоит на ножке
panels-foot-diameter = Диаметр ножки
panels-foot-diameter-hint = Ножка на столе или на рафте
panels-foot-height = Высота ножки
panels-foot-height-hint = Высота конической ножки
panels-placement = Расстановка
panels-overhang-angle = Угол нависания
panels-overhang-angle-hint = Грани, смотрящие вниз и более пологие, чем этот угол (от стола), нуждаются в поддержках
panels-density-supports-hint = Больше или меньше поддержек на ту же площадь
panels-safe-distance = Безопасное расстояние
panels-safe-distance-hint = Держать тела поддержек на таком расстоянии от модели
panels-lift-height = Высота подъёма
panels-lift-height-hint = Насколько поднять модель при добавлении поддержек
panels-brace-spacing = Шаг распорок
panels-brace-spacing-hint = Расстояние между распорками
panels-brace-automatic-supports = Связывать автоматические поддержки
panels-brace-automatic-supports-hint = Соединять соседние поддержки распорками
panels-brace-supports-added-by-hand = Связывать поддержки, добавленные вручную
panels-brace-supports-added-by-hand-hint = Новая ручная поддержка соединяется с соседними
panels-let-close-supports-share-a-trunk = Общий ствол для близких поддержек
panels-let-close-supports-share-a-trunk-hint = Поддержка рядом с другой наклоняется и присоединяется к ней: меньше ножек, меньше основа
panels-support-islands = Поддерживать острова
panels-support-islands-hint = Части слоя, под которыми ничего нет
panels-base = Основа
panels-thickness = Толщина
panels-margin = Отступ
panels-margin-hint = Насколько рафт выступает за поддержки

# Вкладка «Опустошение».
panels-used-by-hollow-and-the-drain-holes = Используется опустошением и дренажными отверстиями на шаге «Подготовка». Хранится вместе с проектом.
panels-walls = Стенки
panels-wall-thickness = Толщина стенки
panels-precision = Точность
panels-precision-hint = Размер вокселя для внутренней стенки. Меньше — медленнее и точнее.
panels-fill-pockets-under = Заполнять полости меньше
panels-fill-pockets-under-hint = Замкнутые полости меньше этого размера заполняются снова: они только задерживают смолу. 0 — оставить все.
panels-drain-holes = Дренажные отверстия
panels-depth = Глубина
panels-depth-hint = Насколько глубоко отверстие входит в стенку

# Вкладка «Объект»: поля преобразования выбранного объекта.
panels-select-an-object-to-see-its-settings = Выберите объект, чтобы увидеть его настройки
panels-object-size-line = { $x } × { $y } × { $z } mm   ·   треугольников: { $tris }
panels-position = Положение
panels-rotation = Поворот
panels-size = Размер
panels-keep-proportions = Сохранять пропорции

# Строка состояния под 3D-видом.
panels-no-printer = принтер не выбран
panels-no-resin = смола не выбрана
panels-not-saved = не сохранено
panels-status-line = ·  { $printer }  ·  { $resin }  ·  { $height } mm, { $exposure } s  ·  слоёв: { $layers } ≈ { $time }  ·  { $file }{ $dirty }

# Окно настроек.
panels-look = Оформление
panels-theme-default = По умолчанию — спокойные цвета, оранжевые контуры
panels-theme-art = Art — янтарные кристальные границы
panels-dark = Тёмная
panels-light = Светлая
panels-interface-size = Размер интерфейса
panels-3d-view = 3D-вид
panels-turn-speed = Скорость поворота
panels-grid-on-the-plate = Сетка на столе
panels-grid-on-the-plate-hint = Линии каждые 10 mm
panels-build-volume = Объём печати
panels-build-volume-hint = Коробка объёма печати принтера
panels-color-overhangs = Красить нависания
panels-color-overhangs-hint = Грани, которым нужны поддержки, окрашиваются
panels-from-below-only-the-base-outline = Снизу: только контур основы
panels-from-below-only-the-base-outline-hint = Если смотреть из-под стола, стол всё скрывает: рисуется только контур основы поддержек
panels-turn-the-view-the-other-way = Поворачивать вид в другую сторону
panels-turn-the-view-the-other-way-hint = Вращение мышью в обратную сторону
panels-wheel-up-zooms-out = Колесо вверх отдаляет
panels-wheel-up-zooms-out-hint = Масштаб колесом в обратную сторону
panels-prepare = Подготовка
panels-support-level-of-a-new-project = Уровень поддержек нового проекта
panels-check-islands-after-adding-supports = Проверять острова после добавления поддержек
panels-check-islands-after-adding-supports-hint = Искать части, которые печатались бы в воздухе, каждый раз при добавлении поддержек
panels-files = Файлы
panels-autosave-every = Автосохранение каждые
panels-autosave-copy = Копия несохранённого проекта попадает в папку данных как autosave.copal
panels-remember-the-last-folder = Запоминать последнюю папку
panels-remember-the-last-folder-hint = Диалоги файлов открываются там, где вы были в последний раз
panels-ask-before-overwriting = Спрашивать перед перезаписью
panels-ask-before-overwriting-hint = Экспорт никогда не перезаписывает файл без спроса
panels-print-history-and-slicing = История печати и нарезка
panels-exports-kept-in-the-history = Сколько экспортов хранить в истории
panels-zero-means-all = (0 = все)
panels-threads-for-slicing = Потоки для нарезки
panels-threads-apply-from-the-next-start = Число потоков применится после следующего запуска
panels-lines-kept = Сколько строк хранить
panels-keyboard = Клавиатура
panels-show-shortcuts = Показать горячие клавиши
panels-show-shortcuts-hint = Все клавиши, которые слушает Copal (F1)
panels-saved-to = Сохраняется в { $path }
panels-also-settings-in-the-console = Ещё: `settings` в консоли или copal-cli, например settings theme=art mode=light

# Сколько уйдёт на последний экспорт.
panels-ready-to-print = Готово к печати
panels-print-time-hint = Оценка по экспозиции, паузам и скоростям подъёма
panels-layers-high = { $layers } · { $height } mm в высоту
panels-resin-hint = Всё, что печатается: модели, поддержки и основа
panels-weight = Вес
panels-weight-hint = Объём смолы × плотность (вкладка «Смола»)
panels-price-summary-hint = Объём смолы × цена смолы (вкладка «Смола»)
panels-type-the-resin-price-below = введите цену смолы ниже
panels-resin-price = Цена смолы
panels-print-history-hint = Каждый экспорт с копией проекта, поддержками и настройками

# Окно истории печати.
panels-exports-line = Экспортов: { $n } · { $dir }
panels-nothing-yet-every-export-lands-here = Пока пусто. Каждый экспорт попадает сюда с копией проекта.
panels-history-line = { $date } · { $printer } · { $resin }
panels-history-details = слоёв: { $layers } × { $layer_height } mm · { $height } mm · { $volume } ml{ $extra } · ≈ { $time } · экспозиция { $exposure } s, нижние слои: { $bottom_layers } × { $bottom_exposure } s
panels-rating-of-5 = { $n } из 5
panels-printed-well = Напечаталось хорошо
panels-failed = Не получилось
panels-note-hint = заметка: что получилось, а что нет
panels-open-project = Открыть проект
panels-open-project-hint = Проект ровно таким, каким он был нарезан, новой несохранённой копией
panels-show-folder = Показать папку
panels-min-short =  мин
