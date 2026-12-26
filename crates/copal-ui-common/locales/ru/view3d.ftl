# 3D-вид: строки под ним, кнопки над ним, ползунок слоёв и предпросмотр слоёв.

# Модель, которая не напечатается там, где стоит.
view3d-is-outside-the-build-volume = { $name } выходит за объём печати
view3d-models-are-outside-the-build-volume = Модели вне объёма печати: { $count }

# Что делает перетаскивание, в числах (моноширинным шрифтом под видом).
view3d-rotation-readout = поворот  X { $x }°   Y { $y }°   Z { $z }°
view3d-scale-readout = масштаб  X { $x } %   Y { $y } %   Z { $z } %
view3d-position-readout = позиция  X { $x }   Y { $y }   Z { $z } mm

# Подсказка для активного инструмента подготовки.
view3d-click-supports-to-select = Кликните по поддержке, чтобы выбрать её · Shift+клик добавляет · Delete удаляет · Esc выходит
view3d-click-on-the-model-to-add-a-support = Кликните по модели, чтобы добавить поддержку · Esc выходит
view3d-click-a-support-to-remove-it = Кликните по поддержке, чтобы удалить её вместе с распорками · Esc выходит
view3d-click-on-the-model-to-add-a-drain-hole = Кликните по модели, чтобы добавить дренажное отверстие · Esc выходит

# Не удалось запустить отрисовку OpenGL.
view3d-3d-view-not-available = 3D-вид недоступен: { $error }

# Кнопки над видом: камера, нависания, ручки.
view3d-iso = Изо
view3d-front-left-view-from-above = Вид спереди-слева сверху (4)
view3d-top = Сверху
view3d-from-above = Сверху (5)
view3d-front = Спереди
view3d-from-the-front = Спереди (6)
view3d-side = Сбоку
view3d-from-the-right-side = Справа (7)
view3d-fit = Вписать
view3d-show-the-whole-plate-and-every-model = Показать весь стол и все модели (F или двойной клик)
view3d-overhangs = Нависания
view3d-overhangs-on = Нависания: вкл
view3d-color-the-faces-that-need-supports = Окрашивать грани, которым нужны поддержки (O). На этапе подготовки всегда включено.
view3d-move = Сдвиг
view3d-move-handles = Ручки перемещения ({ $key }). Ctrl — привязка.
view3d-rotate = Поворот
view3d-rotate-handles = Ручки вращения ({ $key }). Ctrl — привязка.
view3d-scale = Масштаб
view3d-scale-handles = Ручки масштабирования ({ $key }). Ctrl — привязка.
view3d-handles = Ручки
view3d-smaller-gizmo = Гизмо меньше
view3d-bigger-gizmo = Гизмо больше
view3d-show-the-sliced-layers = Показать нарезанные слои (L)
view3d-drop-stl-obj-or-3mf-files-here = Перетащите сюда файлы STL, OBJ или 3MF или нажмите «Импорт» (Ctrl+I)

# Ползунок слоёв справа от вида.
view3d-layer-shown-in-the-3d-view = Слой, показанный в 3D-виде
view3d-look-at-the-model-up-to-this-layer = Смотреть на модель до этого слоя. { $up } / { $down } двигают ползунок, двойной клик показывает все слои.
view3d-show-every-layer = Показать все слои

# Предпросмотр слоёв на шаге экспорта.
view3d-3d-view = 3D-вид
view3d-back-to-the-3d-view = Вернуться в 3D-вид (L)
view3d-layer = слой
view3d-front-edge = спереди
view3d-layer-info = Слой { $n } / { $total }   ·   z { $z } mm   ·   экспозиция { $exposure } s
view3d-nothing-to-slice = Нечего нарезать
