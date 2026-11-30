use crate::dict::DICT;
use once_cell::sync::Lazy;
use std::borrow::Cow;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    Ru,
    #[default]
    En,
    De,
    Fr,
    Zh,
    Ja,
}

impl Lang {
    pub fn all() -> [Lang; 6] {
        [Lang::Ru, Lang::En, Lang::De, Lang::Fr, Lang::Zh, Lang::Ja]
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::En => "en",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::Ru => "РУССКИЙ",
            Lang::En => "ENGLISH",
            Lang::De => "DEUTSCH",
            Lang::Fr => "FRANÇAIS",
            Lang::Zh => "中文",
            Lang::Ja => "日本語",
        }
    }

    pub fn from_code(code: &str) -> Lang {
        match code {
            "ru" => Lang::Ru,
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "zh" => Lang::Zh,
            "ja" => Lang::Ja,
            // Неизвестный код — английский как язык по умолчанию.
            _ => Lang::En,
        }
    }

    fn index(self) -> Option<usize> {
        match self {
            Lang::Ru => None,
            Lang::En => Some(0),
            Lang::De => Some(1),
            Lang::Fr => Some(2),
            Lang::Zh => Some(3),
            Lang::Ja => Some(4),
        }
    }
}

static EXTRA: &[(&str, [&str; 5])] = &[
    ("СВЕРНУТЬ", ["COLLAPSE", "EINKLAPPEN", "RÉDUIRE", "收起", "折りたたむ"]),
    ("РАЗВЕРНУТЬ", ["EXPAND", "AUSKLAPPEN", "DÉVELOPPER", "展开", "展開"]),
    ("ОЧЕРЕДЬ", ["QUEUE", "WARTESCHLANGE", "FILE", "队列", "キュー"]),
    ("ОЧЕРЕДЬ ПУСТА", ["QUEUE IS EMPTY", "WARTESCHLANGE LEER", "FILE VIDE", "队列为空", "キューは空です"]),
    ("ЗВУК", ["SOUND", "KLANG", "SON", "声音", "サウンド"]),
    ("ТЕМА", ["THEME", "DESIGN", "THÈME", "主题", "テーマ"]),
    ("ТЕМЫ", ["THEMES", "DESIGNS", "THÈMES", "主题", "テーマ"]),
    ("ЯЗЫК", ["LANGUAGE", "SPRACHE", "LANGUE", "语言", "言語"]),
    ("ЯЗЫК ИНТЕРФЕЙСА", ["INTERFACE LANGUAGE", "SPRACHE DER OBERFLÄCHE", "LANGUE DE L'INTERFACE", "界面语言", "表示言語"]),
    ("ШРИФТЫ", ["FONTS", "SCHRIFTEN", "POLICES", "字体", "フォント"]),
    ("О ПРОГРАММЕ", ["ABOUT", "ÜBER", "À PROPOS", "关于", "情報"]),
    ("ПАПКА С МУЗЫКОЙ", ["MUSIC FOLDER", "MUSIKORDNER", "DOSSIER MUSIQUE", "音乐文件夹", "音楽フォルダ"]),
    ("ПАПКА НЕ ВЫБРАНА", ["NO FOLDER SELECTED", "KEIN ORDNER GEWÄHLT", "AUCUN DOSSIER SÉLECTIONNÉ", "未选择文件夹", "フォルダ未選択"]),
    ("ВЫБРАТЬ ПАПКУ", ["CHOOSE FOLDER", "ORDNER WÄHLEN", "CHOISIR UN DOSSIER", "选择文件夹", "フォルダを選択"]),
    ("СКАНИРОВАТЬ ПАПКУ", ["SCAN FOLDER", "ORDNER SCANNEN", "ANALYSER LE DOSSIER", "扫描文件夹", "フォルダをスキャン"]),
    ("СКАНИРОВАТЬ", ["SCAN", "SCANNEN", "ANALYSER", "扫描", "スキャン"]),
    ("ПЕРЕСКАНИРОВАТЬ", ["RESCAN", "NEU SCANNEN", "RÉANALYSER", "重新扫描", "再スキャン"]),
    ("ИДЁТ СКАНИРОВАНИЕ", ["SCANNING", "SCANNEN LÄUFT", "ANALYSE EN COURS", "正在扫描", "スキャン中"]),
    ("СКАНИРОВАНИЕ ЗАВЕРШЕНО", ["SCAN COMPLETE", "SCAN ABGESCHLOSSEN", "ANALYSE TERMINÉE", "扫描完成", "スキャン完了"]),
    ("СОХРАНИТЬ", ["SAVE", "SPEICHERN", "ENREGISTRER", "保存", "保存"]),
    ("СОХРАНИТЬ ИЗМЕНЕНИЯ", ["SAVE CHANGES", "ÄNDERUNGEN SPEICHERN", "ENREGISTRER LES MODIFICATIONS", "保存更改", "変更を保存"]),
    ("ОТМЕНА", ["CANCEL", "ABBRECHEN", "ANNULER", "取消", "キャンセル"]),
    ("УДАЛИТЬ", ["DELETE", "LÖSCHEN", "SUPPRIMER", "删除", "削除"]),
    ("СОЗДАТЬ", ["CREATE", "ERSTELLEN", "CRÉER", "创建", "作成"]),
    ("ДОБАВИТЬ", ["ADD", "HINZUFÜGEN", "AJOUTER", "添加", "追加"]),
    ("ГОТОВО", ["DONE", "FERTIG", "TERMINÉ", "完成", "完了"]),
    ("ВЫБРАТЬ", ["SELECT", "AUSWÄHLEN", "SÉLECTIONNER", "选择", "選択"]),
    ("ВЫБРАТЬ ВСЕ", ["SELECT ALL", "ALLE AUSWÄHLEN", "TOUT SÉLECTIONNER", "全选", "すべて選択"]),
    ("СНЯТЬ ВЫДЕЛЕНИЕ", ["CLEAR SELECTION", "AUSWAHL AUFHEBEN", "EFFACER LA SÉLECTION", "取消选择", "選択を解除"]),
    ("ВЫБРАНО", ["SELECTED", "AUSGEWÄHLT", "SÉLECTIONNÉ", "已选择", "選択中"]),
    ("СЛУШАТЬ ВСЁ", ["PLAY ALL", "ALLE ABSPIELEN", "TOUT LIRE", "播放全部", "すべて再生"]),
    ("ТЕКСТ НЕ НАЙДЕН", ["NO LYRICS FOUND", "KEIN TEXT GEFUNDEN", "PAROLES INTROUVABLES", "未找到歌词", "歌詞が見つかりません"]),
    ("Ищем текст в интернете.", ["Searching for lyrics online.", "Songtext wird online gesucht.", "Recherche des paroles en ligne.", "正在在线搜索歌词。", "歌詞をオンラインで検索しています。"]),
    ("ПОДЕЛИТЬСЯ", ["SHARE", "TEILEN", "PARTAGER", "分享", "共有"]),
    ("СКОПИРОВАТЬ ПУТЬ", ["COPY PATH", "PFAD KOPIEREN", "COPIER LE CHEMIN", "复制路径", "パスをコピー"]),
    ("ПОКАЗАТЬ В ПАПКЕ", ["SHOW IN FOLDER", "IM ORDNER ZEIGEN", "AFFICHER DANS LE DOSSIER", "在文件夹中显示", "フォルダで表示"]),
    ("СОХРАНИТЬ КОПИЮ", ["SAVE COPY", "KOPIE SPEICHERN", "ENREGISTRER UNE COPIE", "保存副本", "コピーを保存"]),
    ("ОБНОВИТЬ ОБЛОЖКУ", ["REFRESH COVER", "COVER AKTUALISIEREN", "ACTUALISER LA POCHETTE", "刷新封面", "カバーを更新"]),
    ("СБРОСИТЬ ОБЛОЖКУ", ["RESET COVER", "COVER ZURÜCKSETZEN", "RÉINITIALISER LA POCHETTE", "重置封面", "カバーをリセット"]),
    ("ВЫБРАТЬ ИЗОБРАЖЕНИЕ", ["CHOOSE IMAGE", "BILD WÄHLEN", "CHOISIR UNE IMAGE", "选择图片", "画像を選択"]),
    ("ВЫБРАТЬ ОБЛОЖКУ", ["CHOOSE COVER", "COVER WÄHLEN", "CHOISIR LA POCHETTE", "选择封面", "カバーを選択"]),
    ("СМЕНИТЬ ОБЛОЖКУ", ["CHANGE COVER", "COVER ÄNDERN", "CHANGER LA POCHETTE", "更换封面", "カバーを変更"]),
    ("ИЗМЕНИТЬ ТРЕК", ["EDIT TRACK", "TITEL BEARBEITEN", "MODIFIER LE MORCEAU", "编辑曲目", "曲を編集"]),
    ("НАЗВАНИЕ", ["TITLE", "TITEL", "TITRE", "标题", "タイトル"]),
    ("ИСПОЛНИТЕЛЬ", ["ARTIST", "KÜNSTLER", "ARTISTE", "艺术家", "アーティスト"]),
    ("АЛЬБОМ", ["ALBUM", "ALBUM", "ALBUM", "专辑", "アルバム"]),
    ("НОВЫЙ ПЛЕЙЛИСТ", ["NEW PLAYLIST", "NEUE PLAYLIST", "NOUVELLE PLAYLIST", "新建播放列表", "新しいプレイリスト"]),
    ("РЕДАКТИРОВАТЬ", ["EDIT", "BEARBEITEN", "MODIFIER", "编辑", "編集"]),
    ("ОПИСАНИЕ", ["DESCRIPTION", "BESCHREIBUNG", "DESCRIPTION", "描述", "説明"]),
    ("ОБЛОЖКА", ["COVER", "COVER", "POCHETTE", "封面", "カバー"]),
    ("ДОБАВИТЬ В ПЛЕЙЛИСТ", ["ADD TO PLAYLIST", "ZUR PLAYLIST HINZUFÜGEN", "AJOUTER À LA PLAYLIST", "添加到播放列表", "プレイリストに追加"]),
    ("УБРАТЬ ИЗ ПЛЕЙЛИСТА", ["REMOVE FROM PLAYLIST", "AUS PLAYLIST ENTFERNEN", "RETIRER DE LA PLAYLIST", "从播放列表移除", "プレイリストから削除"]),
    ("УБРАТЬ ИЗ ИЗБРАННОГО", ["REMOVE FROM FAVORITES", "AUS FAVORITEN ENTFERNEN", "RETIRER DES FAVORIS", "取消收藏", "お気に入りから削除"]),
    ("В ИЗБРАННОЕ", ["ADD TO FAVORITES", "ZU FAVORITEN", "AJOUTER AUX FAVORIS", "添加收藏", "お気に入りに追加"]),
    ("ПРЕСЕТЫ", ["PRESETS", "VOREINSTELLUNGEN", "PRÉRÉGLAGES", "预设", "プリセット"]),
    ("СОХРАНИТЬ ПРЕСЕТ", ["SAVE PRESET", "VOREINSTELLUNG SPEICHERN", "ENREGISTRER LE PRÉRÉGLAGE", "保存预设", "プリセットを保存"]),
    ("СБРОСИТЬ НАСТРОЙКИ", ["RESET SETTINGS", "EINSTELLUNGEN ZURÜCKSETZEN", "RÉINITIALISER LES RÉGLAGES", "重置设置", "設定をリセット"]),
    ("СКОРОСТЬ", ["SPEED", "GESCHWINDIGKEIT", "VITESSE", "速度", "速度"]),
    ("БАС", ["BASS", "BASS", "BASSES", "低音", "低音"]),
    ("ГРОМКОСТЬ", ["LOUDNESS", "LAUTHEIT", "VOLUME", "响度", "音量"]),
    ("РЕВЕРБ", ["REVERB", "HALL", "RÉVERBÉRATION", "混响", "リバーブ"]),
    ("ЭКВАЛАЙЗЕР", ["EQUALIZER", "ENTZERRER", "ÉGALISEUR", "均衡器", "イコライザー"]),
    ("СИСТЕМНЫЙ", ["SYSTEM", "SYSTEM", "SYSTÈME", "系统", "システム"]),
    ("ОСНОВНОЙ", ["BODY", "FLIESSTEXT", "TEXTE", "正文", "本文"]),
    ("ЗАГОЛОВКИ", ["HEADINGS", "ÜBERSCHRIFTEN", "TITRES", "标题", "見出し"]),
    ("БРЕНД", ["BRAND", "MARKE", "MARQUE", "品牌", "ブランド"]),
    ("ЭКСПОРТ", ["EXPORT", "EXPORTIEREN", "EXPORTER", "导出", "エクスポート"]),
    ("ИМПОРТ", ["IMPORT", "IMPORTIEREN", "IMPORTER", "导入", "インポート"]),
    ("СОЗДАТЬ ТЕМУ", ["CREATE THEME", "DESIGN ERSTELLEN", "CRÉER UN THÈME", "创建主题", "テーマを作成"]),
    ("РЕДАКТИРОВАТЬ ТЕМУ", ["EDIT THEME", "DESIGN BEARBEITEN", "MODIFIER LE THÈME", "编辑主题", "テーマを編集"]),
    ("УДАЛИТЬ ТЕМУ", ["DELETE THEME", "DESIGN LÖSCHEN", "SUPPRIMER LE THÈME", "删除主题", "テーマを削除"]),
    ("ПРИМЕНИТЬ", ["APPLY", "ANWENDEN", "APPLIQUER", "应用", "適用"]),
    ("ВЕРСИЯ", ["VERSION", "VERSION", "VERSION", "版本", "バージョン"]),
    ("ЛИЦЕНЗИИ", ["LICENSES", "LIZENZEN", "LICENCES", "许可证", "ライセンス"]),
    ("БИБЛИОТЕКА ПУСТА", ["LIBRARY IS EMPTY", "BIBLIOTHEK IST LEER", "BIBLIOTHÈQUE VIDE", "音乐库为空", "ライブラリは空です"]),
    ("ДОБАВЬТЕ ПАПКУ С МУЗЫКОЙ", ["ADD A MUSIC FOLDER", "MUSIKORDNER HINZUFÜGEN", "AJOUTEZ UN DOSSIER MUSIQUE", "添加音乐文件夹", "音楽フォルダを追加"]),
    ("НАЖМИТЕ, ЧТОБЫ ВЫБРАТЬ ПАПКУ", ["CLICK TO CHOOSE A FOLDER", "KLICKEN SIE, UM EINEN ORDNER ZU WÄHLEN", "CLIQUEZ POUR CHOISIR UN DOSSIER", "点击选择文件夹", "クリックしてフォルダを選択"]),
    ("ПОИСК", ["SEARCH", "SUCHE", "RECHERCHE", "搜索", "検索"]),
    ("СОРТИРОВКА", ["SORT", "SORTIEREN", "TRIER", "排序", "並べ替え"]),
    ("РЕВЕРС", ["REVERSE", "UMGEKEHRT", "INVERSER", "反向", "逆順"]),
    ("ПО НАЗВАНИЮ", ["BY TITLE", "NACH TITEL", "PAR TITRE", "按标题", "タイトル順"]),
    ("ПО ДАТЕ ДОБАВЛЕНИЯ", ["BY DATE ADDED", "NACH HINZUGEFÜGT", "PAR DATE D'AJOUT", "按添加日期", "追加日順"]),
    ("ПО ИЗМЕНЕНИЮ", ["BY MODIFIED", "NACH ÄNDERUNG", "PAR MODIFICATION", "按修改时间", "更新日順"]),
    ("ПО НОМЕРУ", ["BY TRACK NO", "NACH TITELNUMMER", "PAR NUMÉRO", "按曲目编号", "曲番号順"]),
    ("ПОРЯДОК ПЛЕЙЛИСТА", ["PLAYLIST ORDER", "PLAYLIST-REIHENFOLGE", "ORDRE DE LA PLAYLIST", "播放列表顺序", "プレイリスト順"]),
    ("ЧАСОВ", ["HOURS", "STUNDEN", "HEURES", "小时", "時間"]),
    ("МИНУТ", ["MINUTES", "MINUTEN", "MINUTES", "分钟", "分"]),
    ("НИЧЕГО НЕ НАЙДЕНО", ["NOTHING FOUND", "NICHTS GEFUNDEN", "RIEN TROUVÉ", "未找到", "見つかりません"]),
    ("СБРОСИТЬ", ["RESET", "ZURÜCKSETZEN", "RÉINITIALISER", "重置", "リセット"]),
    ("ПАУЗА", ["PAUSE", "PAUSE", "PAUSE", "暂停", "一時停止"]),
    ("ИГРАЕТ", ["PLAYING", "SPIELT", "LECTURE", "播放中", "再生中"]),
    ("ДА", ["YES", "JA", "OUI", "是", "はい"]),
    ("НЕТ", ["NO", "NEIN", "NON", "否", "いいえ"]),
    ("УДАЛИТЬ ИЗ БИБЛИОТЕКИ", ["REMOVE FROM LIBRARY", "AUS BIBLIOTHEK ENTFERNEN", "RETIRER DE LA BIBLIOTHÈQUE", "从音乐库移除", "ライブラリから削除"]),
    ("ФАЙЛЫ НА ДИСКЕ НЕ УДАЛЯЮТСЯ", ["FILES ON DISK ARE KEPT", "DATEIEN AUF DER FESTPLATTE BLEIBEN", "LES FICHIERS SUR LE DISQUE SONT CONSERVÉS", "磁盘上的文件会保留", "ディスク上のファイルは残ります"]),
    ("УДАЛИТЬ ПЛЕЙЛИСТ", ["DELETE PLAYLIST", "PLAYLIST LÖSCHEN", "SUPPRIMER LA PLAYLIST", "删除播放列表", "プレイリストを削除"]),
    ("ПОДТВЕРДИТЕ", ["CONFIRM", "BESTÄTIGEN", "CONFIRMER", "确认", "確認"]),
    ("УЖЕ В ПЛЕЙЛИСТЕ", ["ALREADY IN PLAYLIST", "BEREITS IN DER PLAYLIST", "DÉJÀ DANS LA PLAYLIST", "已在播放列表中", "すでにプレイリストにあります"]),
    ("ПЛЕЙЛИСТ СОЗДАН", ["PLAYLIST CREATED", "PLAYLIST ERSTELLT", "PLAYLIST CRÉÉE", "播放列表已创建", "プレイリストを作成しました"]),
    ("ДОБАВЛЕНО ТРЕКОВ", ["TRACKS ADDED", "TITEL HINZUGEFÜGT", "MORCEAUX AJOUTÉS", "已添加曲目", "曲を追加しました"]),
    ("ФАЙЛ НЕ НАЙДЕН", ["FILE NOT FOUND", "DATEI NICHT GEFUNDEN", "FICHIER INTROUVABLE", "未找到文件", "ファイルが見つかりません"]),
    ("ОШИБКА", ["ERROR", "FEHLER", "ERREUR", "错误", "エラー"]),
    ("ПАПКА", ["FOLDER", "ORDNER", "DOSSIER", "文件夹", "フォルダ"]),
    ("ВСЕГО", ["TOTAL", "GESAMT", "TOTAL", "总计", "合計"]),
    ("БЕЗ АЛЬБОМА", ["NO ALBUM", "OHNE ALBUM", "SANS ALBUM", "无专辑", "アルバムなし"]),
    ("НЕИЗВЕСТНЫЙ ИСПОЛНИТЕЛЬ", ["UNKNOWN ARTIST", "UNBEKANNTER KÜNSTLER", "ARTISTE INCONNU", "未知艺术家", "不明なアーティスト"]),
    ("НАЗАД", ["BACK", "ZURÜCK", "RETOUR", "返回", "戻る"]),
    ("ЗАКРЫТЬ", ["CLOSE", "SCHLIESSEN", "FERMER", "关闭", "閉じる"]),
    ("ПОЛНОЭКРАННЫЙ РЕЖИМ", ["FULLSCREEN", "VOLLBILD", "PLEIN ÉCRAN", "全屏", "全画面"]),
    ("СВЕРНУТЬ ОКНО", ["COLLAPSE WINDOW", "FENSTER VERKLEINERN", "RÉDUIRE LA FENÊTRE", "缩小窗口", "ウィンドウを縮小"]),
    ("ОБНОВИТЬ", ["REFRESH", "AKTUALISIEREN", "ACTUALISER", "刷新", "更新"]),
    ("ВЫБЕРИТЕ ПАПКУ С АУДИОФАЙЛАМИ", ["CHOOSE A FOLDER WITH AUDIO FILES", "WÄHLEN SIE EINEN ORDNER MIT AUDIODATEIEN", "CHOISISSEZ UN DOSSIER AVEC DES FICHIERS AUDIO", "选择包含音频文件的文件夹", "音声ファイルのフォルダを選択"]),
    ("ОЧЕРЕДЬ ВОСПРОИЗВЕДЕНИЯ", ["PLAYBACK QUEUE", "WIEDERGABELISTE", "FILE DE LECTURE", "播放队列", "再生キュー"]),
    ("ПЕРЕМЕШАТЬ", ["SHUFFLE", "ZUFALLSWIEDERGABE", "ALÉATOIRE", "随机播放", "シャッフル"]),
    ("ПОВТОР", ["REPEAT", "WIEDERHOLEN", "RÉPÉTER", "重复", "リピート"]),
    ("ПОВТОР ОДНОГО", ["REPEAT ONE", "EINEN WIEDERHOLEN", "RÉPÉTER UN", "单曲循环", "1曲リピート"]),
    ("ВСЕ ТРЕКИ", ["ALL TRACKS", "ALLE TITEL", "TOUS LES MORCEAUX", "全部曲目", "すべての曲"]),
    ("ТРЕКИ", ["TRACKS", "TITEL", "MORCEAUX", "曲目", "曲"]),
    ("ПЛЕЙЛИСТЫ", ["PLAYLISTS", "PLAYLISTS", "PLAYLISTS", "播放列表", "プレイリスト"]),
    ("АЛЬБОМЫ", ["ALBUMS", "ALBEN", "ALBUMS", "专辑", "アルバム"]),
    ("ПЛЕЕР", ["PLAYER", "PLAYER", "LECTEUR", "播放器", "プレイヤー"]),
    ("ОТКРЫТЬ ПАПКУ", ["OPEN FOLDER", "ORDNER ÖFFNEN", "OUVRIR LE DOSSIER", "打开文件夹", "フォルダを開く"]),
    ("ПОКАЗАТЬ ОЧЕРЕДЬ", ["SHOW QUEUE", "WARTESCHLANGE ZEIGEN", "AFFICHER LA FILE", "显示队列", "キューを表示"]),
    ("СКРЫТЬ ОЧЕРЕДЬ", ["HIDE QUEUE", "WARTESCHLANGE AUSBLENDEN", "MASQUER LA FILE", "隐藏队列", "キューを隠す"]),
    ("НАСТРОЙКИ ЗВУКА", ["SOUND SETTINGS", "KLANGEINSTELLUNGEN", "RÉGLAGES DU SON", "声音设置", "サウンド設定"]),
    ("ВЫКЛЮЧЕНО", ["OFF", "AUS", "DÉSACTIVÉ", "关闭", "オフ"]),
    ("ВКЛЮЧЕНО", ["ON", "AN", "ACTIVÉ", "开启", "オン"]),
    ("ТЕКСТ", ["LYRICS", "TEXT", "PAROLES", "歌词", "歌詞"]),
    ("СЛУШАТЬ", ["PLAY", "ABSPIELEN", "LIRE", "播放", "再生"]),
    ("ДОБАВИТЬ В ОЧЕРЕДЬ", ["ADD TO QUEUE", "ZUR WARTESCHLANGE", "AJOUTER À LA FILE", "添加到队列", "キューに追加"]),
    ("УБРАТЬ ИЗ ОЧЕРЕДИ", ["REMOVE FROM QUEUE", "AUS WARTESCHLANGE", "RETIRER DE LA FILE", "从队列移除", "キューから削除"]),
    ("СЕЙЧАС ИГРАЕТ", ["NOW PLAYING", "SPIELT JETZT", "EN LECTURE", "正在播放", "再生中"]),
    ("СЛЕДУЮЩИЙ ТРЕК", ["NEXT TRACK", "NÄCHSTER TITEL", "MORCEAU SUIVANT", "下一首", "次の曲"]),
    ("ПРЕДЫДУЩИЙ ТРЕК", ["PREVIOUS TRACK", "VORHERIGER TITEL", "MORCEAU PRÉCÉDENT", "上一首", "前の曲"]),
    ("ПРИОСТАНОВИТЬ", ["PAUSE", "PAUSIEREN", "METTRE EN PAUSE", "暂停", "一時停止"]),
    ("ПРОДОЛЖИТЬ", ["RESUME", "FORTSETZEN", "REPRENDRE", "继续", "再開"]),
    ("СВЕДЕНИЯ О ТРЕКЕ", ["TRACK INFO", "TITELINFO", "INFOS DU MORCEAU", "曲目信息", "曲情報"]),
    ("ОСНОВНЫЕ", ["MAIN", "ALLGEMEIN", "GÉNÉRAL", "主要", "基本"]),
    ("ЛИЧНЫЙ ПЛЕЕР", ["PERSONAL PLAYER", "PERSÖNLICHER PLAYER", "LECTEUR PERSONNEL", "私人播放器", "パーソナルプレイヤー"]),
    ("ПК-ПОРТ", ["DESKTOP PORT", "PC-VERSION", "VERSION PC", "PC 版", "PC版"]),
    ("ПЛЕЙЛИСТ", ["PLAYLIST", "PLAYLIST", "PLAYLIST", "播放列表", "プレイリスト"]),
    ("АЛЬБОМ ПУСТ", ["ALBUM IS EMPTY", "ALBUM LEER", "ALBUM VIDE", "专辑为空", "アルバムは空です"]),
    ("АЛЬБОМОВ", ["ALBUMS", "ALBEN", "ALBUMS", "专辑", "アルバム"]),
    ("ВСТРОЕННАЯ", ["BUILT-IN", "INTEGRIERT", "INTÉGRÉ", "内置", "内蔵"]),
    ("ПОЛЬЗОВАТЕЛЬСКАЯ", ["CUSTOM", "BENUTZERDEFINIERT", "PERSONNALISÉ", "自定义", "カスタム"]),
    ("ПРЕДПРОСМОТР", ["PREVIEW", "VORSCHAU", "APERÇU", "预览", "プレビュー"]),
    ("ИЗМЕНИТЬ", ["EDIT", "BEARBEITEN", "MODIFIER", "编辑", "編集"]),
    ("НЕ ПОДДЕРЖИВАЕТСЯ", ["NOT SUPPORTED", "NICHT UNTERSTÜTZT", "NON PRIS EN CHARGE", "不支持", "未対応"]),
    ("НИЧЕГО НЕ ИГРАЕТ", ["NOTHING IS PLAYING", "NICHTS SPIELT", "RIEN NE JOUE", "没有播放", "再生中ではありません"]),
    ("ТЕГ", ["TAG", "TAG", "TAG", "标签", "タグ"]),
    ("СОСТАВ", ["CONTENTS", "INHALT", "CONTENU", "组成", "構成"]),
    ("СКРЫТЬ АЛЬБОМ", ["HIDE ALBUM", "ALBUM AUSBLENDEN", "MASQUER L'ALBUM", "隐藏专辑", "アルバムを非表示"]),
    ("УДАЛИТЬ АЛЬБОМ", ["DELETE ALBUM", "ALBUM LÖSCHEN", "SUPPRIMER L'ALBUM", "删除专辑", "アルバムを削除"]),
    ("Выберите папку с аудиофайлами", ["Choose a folder with audio files", "Wählen Sie einen Ordner mit Audiodateien", "Choisissez un dossier avec des fichiers audio", "选择包含音频文件的文件夹", "オーディオファイルのフォルダを選択"]),
    ("Можно перетащить папку прямо в окно", ["You can drag a folder into the window", "Sie können einen Ordner ins Fenster ziehen", "Vous pouvez glisser un dossier dans la fenêtre", "可以将文件夹拖入窗口", "フォルダをウィンドウにドラッグできます"]),
    ("Плейлистов пока нет", ["No playlists yet", "Noch keine Playlists", "Aucune playlist pour l'instant", "暂无播放列表", "プレイリストはまだありません"]),
    ("Названия треков, плейлистов и имена артистов не переводятся.", ["Track, playlist and artist names are not translated.", "Titel-, Playlist- und Künstlernamen werden nicht übersetzt.", "Les noms de morceaux, de playlists et d'artistes ne sont pas traduits.", "曲目、播放列表和艺术家名称不翻译。", "曲名、プレイリスト名、アーティスト名は翻訳されません。"]),
    ("Положите файл .lrc рядом с аудиофайлом или повторите поиск.", ["Put an .lrc file next to the audio file or search again.", "Legen Sie eine .lrc-Datei neben die Audiodatei oder suchen Sie erneut.", "Placez un fichier .lrc à côté du fichier audio ou relancez la recherche.", "将 .lrc 文件放在音频文件旁边，或重新搜索。", "オーディオファイルの隣に .lrc ファイルを置くか、再検索してください。"]),
    ("Тема АДАПТИВ берёт цвета из обложки текущего трека.", ["The ADAPTIVE theme takes colors from the current track's cover.", "Das Design ADAPTIV übernimmt Farben aus dem Cover des aktuellen Titels.", "Le thème ADAPTATIF reprend les couleurs de la pochette du morceau actuel.", "自适应主题从当前曲目封面取色。", "アダプティブテーマは現在の曲のカバーから色を取得します。"]),
    ("Свои шрифты можно добавить позже.", ["Custom fonts can be added later.", "Eigene Schriften können später hinzugefügt werden.", "Des polices personnalisées pourront être ajoutées plus tard.", "之后可以添加自定义字体。", "カスタムフォントは後で追加できます。"]),
    ("Локальный музыкальный плеер. Музыка только с этого компьютера, без облака и аккаунтов.", ["Local music player. Music only from this computer, no cloud or accounts.", "Lokaler Musikplayer. Musik nur von diesem Computer, ohne Cloud und Konten.", "Lecteur de musique local. Musique uniquement depuis cet ordinateur, sans cloud ni compte.", "本地音乐播放器。音乐仅来自本机，无云端和账户。", "ローカル音楽プレーヤー。音楽はこのコンピューターのみ、クラウドもアカウントもなし。"]),
    ("Ограничения ПК-порта: эквалайзер, бас, громкость и реверберация Android-версии пока не перенесены. Работают скорость, громкость и повтор/перемешивание.", ["Desktop port limitations: the Android equalizer, bass, loudness and reverb are not ported yet. Speed, volume, shuffle and repeat work.", "Einschränkungen der PC-Version: Equalizer, Bass, Loudness und Hall der Android-Version sind noch nicht portiert. Geschwindigkeit, Lautstärke, Zufall und Wiederholen funktionieren.", "Limites du port PC : l'égaliseur, les basses, la sonie et la réverbération Android ne sont pas encore portés. Vitesse, volume, aléatoire et répétition fonctionnent.", "PC 版限制：Android 版的均衡器、低音、响度和混响尚未移植。速度、音量、随机和重复可用。", "PC版の制限：Android版のイコライザー、低音、ラウドネス、リバーブは未移植です。速度、音量、シャッフル、リピートは動作します。"]),
    ("ОШИБКА: НЕ УДАЛОСЬ ОТКРЫТЬ БАЗУ ДАННЫХ", ["ERROR: COULD NOT OPEN THE DATABASE", "FEHLER: DATENBANK KONNTE NICHT GEÖFFNET WERDEN", "ERREUR : IMPOSSIBLE D'OUVRIR LA BASE DE DONNÉES", "错误：无法打开数据库", "エラー：データベースを開けません"]),
    ("ФАЙЛ НЕ НАЙДЕН", ["FILE NOT FOUND", "DATEI NICHT GEFUNDEN", "FICHIER INTROUVABLE", "文件未找到", "ファイルが見つかりません"]),
    ("УЖЕ В ОЧЕРЕДИ", ["ALREADY IN QUEUE", "BEREITS IN DER WARTESCHLANGE", "DÉJÀ DANS LA FILE", "已在队列中", "すでにキューにあります"]),
    ("ПАПКА НЕ НАЙДЕНА", ["FOLDER NOT FOUND", "ORDNER NICHT GEFUNDEN", "DOSSIER INTROUVABLE", "文件夹未找到", "フォルダが見つかりません"]),
    ("СКАНИРОВАНИЕ ЗАВЕРШЕНО", ["SCAN COMPLETE", "SCAN ABGESCHLOSSEN", "ANALYSE TERMINÉE", "扫描完成", "スキャン完了"]),
    ("ДОБАВЛЕНО В ИЗБРАННОЕ", ["ADDED TO FAVORITES", "ZU FAVORITEN HINZUGEFÜGT", "AJOUTÉ AUX FAVORIS", "已添加到收藏", "お気に入りに追加しました"]),
    ("УБРАНО ИЗ ИЗБРАННОГО", ["REMOVED FROM FAVORITES", "AUS FAVORITEN ENTFERNT", "RETIRÉ DES FAVORIS", "已从收藏移除", "お気に入りから削除しました"]),
    ("СОХРАНЕНО", ["SAVED", "GESPEICHERT", "ENREGISTRÉ", "已保存", "保存しました"]),
    ("УДАЛЕНО ИЗ БИБЛИОТЕКИ", ["REMOVED FROM LIBRARY", "AUS BIBLIOTHEK ENTFERNT", "RETIRÉ DE LA BIBLIOTHÈQUE", "已从音乐库移除", "ライブラリから削除しました"]),
    ("УБРАНО ИЗ ПЛЕЙЛИСТА", ["REMOVED FROM PLAYLIST", "AUS PLAYLIST ENTFERNT", "RETIRÉ DE LA PLAYLIST", "已从播放列表移除", "プレイリストから削除しました"]),
    ("ПЛЕЙЛИСТ СОЗДАН", ["PLAYLIST CREATED", "PLAYLIST ERSTELLT", "PLAYLIST CRÉÉE", "播放列表已创建", "プレイリストを作成しました"]),
    ("ПЛЕЙЛИСТ УДАЛЕН", ["PLAYLIST DELETED", "PLAYLIST GELÖSCHT", "PLAYLIST SUPPRIMÉE", "播放列表已删除", "プレイリストを削除しました"]),
    ("ДОБАВЛЕНО В ПЛЕЙЛИСТ", ["ADDED TO PLAYLIST", "ZUR PLAYLIST HINZUGEFÜGT", "AJOUTÉ À LA PLAYLIST", "已添加到播放列表", "プレイリストに追加しました"]),
    ("УЖЕ В ПЛЕЙЛИСТЕ", ["ALREADY IN PLAYLIST", "BEREITS IN DER PLAYLIST", "DÉJÀ DANS LA PLAYLIST", "已在播放列表中", "すでにプレイリストにあります"]),
    ("НЕ УДАЛОСЬ УСТАНОВИТЬ ОБЛОЖКУ", ["COULD NOT SET THE COVER", "COVER KONNTE NICHT GESETZT WERDEN", "IMPOSSIBLE DE DÉFINIR LA POCHETTE", "无法设置封面", "カバーを設定できません"]),
    ("ПОИСК ОБЛОЖКИ", ["SEARCHING FOR A COVER", "COVER WIRD GESUCHT", "RECHERCHE DE LA POCHETTE", "正在搜索封面", "カバーを検索中"]),
    ("НЕ УДАЛОСЬ ОБНОВИТЬ ОБЛОЖКУ", ["COULD NOT UPDATE THE COVER", "COVER KONNTE NICHT AKTUALISIERT WERDEN", "IMPOSSIBLE DE METTRE À JOUR LA POCHETTE", "无法更新封面", "カバーを更新できません"]),
    ("ОБЛОЖКА ОБНОВЛЕНА", ["COVER UPDATED", "COVER AKTUALISIERT", "POCHETTE MISE À JOUR", "封面已更新", "カバーを更新しました"]),
    ("ОБЛОЖКА СБРОШЕНА", ["COVER RESET", "COVER ZURÜCKGESETZT", "POCHETTE RÉINITIALISÉE", "封面已重置", "カバーをリセットしました"]),
    (
        "КАРТИНКА ЦИТАТЫ",
        ["QUOTE IMAGE", "ZITATBILD", "IMAGE DE CITATION", "引文图片", "引用画像"],
    ),
    ("КАРТИНКА", ["IMAGE", "BILD", "IMAGE", "图片", "画像"]),
    ("РАЗМЕР", ["SIZE", "GRÖSSE", "TAILLE", "大小", "サイズ"]),
    ("ШРИФТ", ["FONT", "SCHRIFT", "POLICE", "字体", "フォント"]),
    (
        "СОХРАНИТЬ КАРТИНКУ",
        ["SAVE IMAGE", "BILD SPEICHERN", "ENREGISTRER L'IMAGE", "保存图片", "画像を保存"],
    ),
    (
        "НЕ УДАЛОСЬ ПОСТРОИТЬ КАРТИНКУ",
        [
            "COULD NOT BUILD THE IMAGE",
            "BILD KONNTE NICHT ERSTELLT WERDEN",
            "IMPOSSIBLE DE CRÉER L'IMAGE",
            "无法生成图片",
            "画像を作成できません",
        ],
    ),
    (
        "НЕ УДАЛОСЬ СОХРАНИТЬ КАРТИНКУ",
        [
            "COULD NOT SAVE THE IMAGE",
            "BILD KONNTE NICHT GESPEICHERT WERDEN",
            "IMPOSSIBLE D'ENREGISTRER L'IMAGE",
            "无法保存图片",
            "画像を保存できません",
        ],
    ),
    (
        "ОБНОВЛЕНИЕ ОБЛОЖЕК",
        [
            "UPDATING COVERS",
            "COVER WERDEN AKTUALISIERT",
            "MISE À JOUR DES POCHETTES",
            "正在更新封面",
            "カバーを更新中",
        ],
    ),
    ("КОПИЯ СОХРАНЕНА", ["COPY SAVED", "KOPIE GESPEICHERT", "COPIE ENREGISTRÉE", "副本已保存", "コピーを保存しました"]),
    ("НЕ УДАЛОСЬ СОХРАНИТЬ КОПИЮ", ["COULD NOT SAVE THE COPY", "KOPIE KONNTE NICHT GESPEICHERT WERDEN", "IMPOSSIBLE D'ENREGISTRER LA COPIE", "无法保存副本", "コピーを保存できません"]),
    ("ПУТЬ СКОПИРОВАН", ["PATH COPIED", "PFAD KOPIERT", "CHEMIN COPIÉ", "路径已复制", "パスをコピーしました"]),
    ("ТЕМА УДАЛЕНА", ["THEME DELETED", "DESIGN GELÖSCHT", "THÈME SUPPRIMÉ", "主题已删除", "テーマを削除しました"]),
    (
        "ВЫ ДЕЙСТВИТЕЛЬНО ХОТИТЕ УДАЛИТЬ ТЕМУ?",
        [
            "DO YOU REALLY WANT TO DELETE THE THEME?",
            "MÖCHTEST DU DAS DESIGN WIRKLICH LÖSCHEN?",
            "VOULEZ-VOUS VRAIMENT SUPPRIMER LE THÈME ?",
            "确定要删除该主题吗？",
            "本当にテーマを削除しますか？",
        ],
    ),
    ("АЛЬБОМ СКРЫТ", ["ALBUM HIDDEN", "ALBUM AUSGEBLENDET", "ALBUM MASQUÉ", "专辑已隐藏", "アルバムを非表示にしました"]),
    ("ТЕМЫ ЭКСПОРТИРОВАНЫ", ["THEMES EXPORTED", "DESIGNS EXPORTIERT", "THÈMES EXPORTÉS", "主题已导出", "テーマをエクスポートしました"]),
    ("НЕ УДАЛОСЬ ЭКСПОРТИРОВАТЬ", ["COULD NOT EXPORT", "EXPORT FEHLGESCHLAGEN", "IMPOSSIBLE D'EXPORTER", "无法导出", "エクスポートできません"]),
    ("ОФОРМЛЕНИЕ И ЦВЕТА", ["APPEARANCE & COLORS", "AUSSEHEN & FARBEN", "APPARENCE ET COULEURS", "外观与颜色", "外観と色"]),
    ("ОСНОВНОЙ, ЗАГОЛОВКИ, БРЕНД", ["BODY, HEADINGS, BRAND", "TEXT, ÜBERSCHRIFTEN, MARKE", "TEXTE, TITRES, MARQUE", "正文、标题、品牌", "本文・見出し・ブランド"]),
    ("СКОРОСТЬ И ГРОМКОСТЬ", ["SPEED & VOLUME", "GESCHWINDIGKEIT & LAUTSTÄRKE", "VITESSE ET VOLUME", "速度与音量", "速度と音量"]),
    ("ВЕРСИЯ И ЛИЦЕНЗИИ", ["VERSION & LICENSES", "VERSION & LIZENZEN", "VERSION ET LICENCES", "版本与许可", "バージョンとライセンス"]),
    ("Пиксельный плеер для вашей музыки", ["A pixel player for your music", "Ein Pixel-Player für deine Musik", "Un lecteur pixel pour votre musique", "为你的音乐而生的像素播放器", "あなたの音楽のためのピクセルプレーヤー"]),
    ("ДОБАВЬТЕ ТРЕКИ ИЗ МЕНЮ ТРЕКА", ["ADD TRACKS FROM THE TRACK MENU", "TITEL ÜBER DAS TITELMENÜ HINZUFÜGEN", "AJOUTEZ DES MORCEAUX DEPUIS LE MENU DU MORCEAU", "从曲目菜单添加曲目", "曲のメニューから曲を追加"]),
    ("АЛЬБОМОВ ПОКА НЕТ", ["NO ALBUMS YET", "NOCH KEINE ALBEN", "AUCUN ALBUM POUR L'INSTANT", "暂无专辑", "アルバムはまだありません"]),
    ("Выберите папку с музыкой", ["Choose a music folder", "Musikordner wählen", "Choisissez un dossier de musique", "选择音乐文件夹", "音楽フォルダを選択"]),
    ("Выберите обложку", ["Choose a cover", "Cover wählen", "Choisissez une pochette", "选择封面", "カバーを選択"]),
    ("Изображения", ["Images", "Bilder", "Images", "图片", "画像"]),
    ("Сохранить копию трека", ["Save a copy of the track", "Kopie des Titels speichern", "Enregistrer une copie du morceau", "保存曲目副本", "曲のコピーを保存"]),
    ("Экспорт тем", ["Export themes", "Designs exportieren", "Exporter les thèmes", "导出主题", "テーマをエクスポート"]),
    ("Импорт тем", ["Import themes", "Designs importieren", "Importer les thèmes", "导入主题", "テーマをインポート"]),
    ("Выделите строку правой кнопкой и добавьте её в цитаты.", ["Select a line with the right mouse button and add it to your quotes.", "Wählen Sie eine Zeile mit der rechten Maustaste und fügen Sie sie Ihren Zitaten hinzu.", "Sélectionnez une ligne avec le bouton droit et ajoutez-la à vos citations.", "用右键选择一行并将其加入引用。", "行を右クリックで選択し、引用に追加します。"]),
    ("ЗАГРУЗКА", ["LOADING", "LADEN", "CHARGEMENT", "加载中", "読み込み中"]),
    ("ЗАГРУЗКА ТРЕКА", ["LOADING TRACK", "TITEL WIRD GELADEN", "CHARGEMENT DU MORCEAU", "正在加载曲目", "曲を読み込み中"]),
    ("DOTO", ["DOTO", "DOTO", "DOTO", "DOTO", "DOTO"]),
    ("GROTESK", ["GROTESK", "GROTESK", "GROTESK", "GROTESK", "GROTESK"]),
    ("PIXEL", ["PIXEL", "PIXEL", "PIXEL", "PIXEL", "PIXEL"]),
    ("PIXTONE / ПЛЕЕР", ["PIXTONE / PLAYER", "PIXTONE / PLAYER", "PIXTONE / LECTEUR", "PIXTONE / 播放器", "PIXTONE / プレイヤー"]),
    ("PIXTONE · ЛИЧНЫЙ ПЛЕЕР", ["PIXTONE · PERSONAL PLAYER", "PIXTONE · PERSÖNLICHER PLAYER", "PIXTONE · LECTEUR PERSONNEL", "PIXTONE · 私人播放器", "PIXTONE · パーソナルプレイヤー"]),
    ("PIXTONE — плеер, который вы запустите снова. Он умеет читать вашу папку с MP3 и хранить музыку только на этом устройстве.", ["PIXTONE is a player you'll come back to. It reads your MP3 folder and keeps your music on this device only.", "PIXTONE ist ein Player, zu dem du zurückkehrst. Er liest deinen MP3-Ordner und behält die Musik nur auf diesem Gerät.", "PIXTONE est un lecteur vers lequel vous reviendrez. Il lit votre dossier MP3 et garde la musique uniquement sur cet appareil.", "PIXTONE 是一个你会反复使用的播放器。它读取你的 MP3 文件夹，音乐只保存在本设备上。", "PIXTONE は何度でも戻ってきたくなるプレイヤー。MP3 フォルダを読み込み、音楽はこの端末だけに保存します。"]),
    ("АДАПТИВ", ["ADAPTIVE", "ADAPTIV", "ADAPTATIF", "自适应", "アダプティブ"]),
    ("БИБЛИОТЕКА", ["LIBRARY", "BIBLIOTHEK", "BIBLIOTHÈQUE", "音乐库", "ライブラリ"]),
    ("В ЦИТАТЫ", ["ADD TO QUOTES", "ZU ZITATEN", "AJOUTER AUX CITATIONS", "添加到引文", "引用に追加"]),
    ("ВКЛЮЧИТЬ", ["ENABLE", "AKTIVIEREN", "ACTIVER", "启用", "有効にする"]),
    ("ВЫБРАТЬ ТРЕК", ["CHOOSE TRACK", "TITEL WÄHLEN", "CHOISIR UN MORCEAU", "选择曲目", "曲を選択"]),
    ("Выберите трек", ["Choose a track", "Wähle einen Titel", "Choisissez un morceau", "请选择曲目", "曲を選択してください"]),
    ("Выберите шрифт", ["Choose a font", "Wähle eine Schrift", "Choisissez une police", "请选择字体", "フォントを選択してください"]),
    ("ДОБАВИТЬ ТРЕКИ", ["ADD TRACKS", "TITEL HINZUFÜGEN", "AJOUTER DES MORCEAUX", "添加曲目", "曲を追加"]),
    ("ЗАГРУЗИТЬ ШРИФТ", ["LOAD FONT", "SCHRIFT LADEN", "CHARGER UNE POLICE", "加载字体", "フォントを読み込む"]),
    ("ИЗБРАННОЕ", ["FAVORITES", "FAVORITEN", "FAVORIS", "收藏", "お気に入り"]),
    ("ИСТОРИЯ", ["HISTORY", "VERLAUF", "HISTORIQUE", "历史记录", "履歴"]),
    ("К ТЕКСТУ", ["BACK TO LYRICS", "ZURÜCK ZUM TEXT", "RETOUR AUX PAROLES", "返回歌词", "歌詞に戻る"]),
    ("КАРТИНКА ЦИТАТЫ", ["QUOTE IMAGE", "ZITATBILD", "IMAGE DE CITATION", "引文图片", "引用画像"]),
    ("КОПИРОВАТЬ", ["COPY", "KOPIEREN", "COPIER", "复制", "コピー"]),
    ("Каталог не отвечает. Проверьте интернет и попробуйте снова.", ["The catalog is not responding. Check your connection and try again.", "Der Katalog antwortet nicht. Prüfe die Verbindung und versuche es erneut.", "Le catalogue ne répond pas. Vérifiez la connexion et réessayez.", "目录无响应。请检查网络后重试。", "カタログが応答しません。接続を確認して再試行してください。"]),
    ("НАСТРОЙКИ", ["SETTINGS", "EINSTELLUNGEN", "PARAMÈTRES", "设置", "設定"]),
    ("НЕ УДАЛОСЬ ПОСТРОИТЬ КАРТИНКУ", ["COULD NOT BUILD THE IMAGE", "BILD KONNTE NICHT ERSTELLT WERDEN", "IMPOSSIBLE DE CRÉER L'IMAGE", "无法生成图片", "画像を作成できません"]),
    ("НЕ УДАЛОСЬ СОХРАНИТЬ КАРТИНКУ", ["COULD NOT SAVE THE IMAGE", "BILD KONNTE NICHT GESPEICHERT WERDEN", "IMPOSSIBLE D'ENREGISTRER L'IMAGE", "无法保存图片", "画像を保存できません"]),
    ("НЕТ СОХРАНЁННЫХ ЦИТАТ", ["NO SAVED QUOTES", "KEINE GESPEICHERTEN ZITATE", "AUCUNE CITATION ENREGISTRÉE", "没有已保存的引文", "保存された引用はありません"]),
    ("ОБЛОЖКИ", ["COVERS", "COVER", "POCHETTES", "封面", "カバー"]),
    ("ОБНОВИТЬ ВСЕ ОБЛОЖКИ", ["UPDATE ALL COVERS", "ALLE COVER AKTUALISIEREN", "METTRE À JOUR TOUTES LES POCHETTES", "更新全部封面", "すべてのカバーを更新"]),
    ("ОБНОВИТЬ ПРОПУЩЕННЫЕ ОБЛОЖКИ", ["UPDATE MISSING COVERS", "FEHLENDE COVER AKTUALISIEREN", "METTRE À JOUR LES POCHETTES MANQUANTES", "更新缺失的封面", "不足しているカバーを更新"]),
    ("ОБНОВЛЕНИЕ ОБЛОЖЕК", ["UPDATING COVERS", "COVER WERDEN AKTUALISIERT", "MISE À JOUR DES POCHETTES", "正在更新封面", "カバーを更新中"]),
    ("ОНЛАЙН-ТРЕКИ · ЗВУК ИЗ ИНТЕРНЕТА", ["ONLINE TRACKS · SOUND FROM THE INTERNET", "ONLINE-TITEL · KLANG AUS DEM INTERNET", "MORCEAUX EN LIGNE · SON DEPUIS INTERNET", "在线曲目 · 网络音频", "オンライン曲 · インターネット音源"]),
    ("ПОВТОРИТЬ", ["RETRY", "WIEDERHOLEN", "RÉESSAYER", "重试", "再試行"]),
    ("Поиск треков и исполнителей", ["Search tracks and artists", "Titel und Künstler suchen", "Rechercher morceaux et artistes", "搜索曲目和艺术家", "曲とアーティストを検索"]),
    ("При изменении скорости пресеты подстраиваются под неё.", ["Presets adjust themselves to the current speed.", "Presets passen sich der aktuellen Geschwindigkeit an.", "Les préréglages s'adaptent à la vitesse actuelle.", "预设会随当前速度自动调整。", "プリセットは現在の速度に合わせて調整されます。"]),
    ("Проверьте интернет и попробуйте снова.", ["Check your connection and try again.", "Prüfe die Verbindung und versuche es erneut.", "Vérifiez la connexion et réessayez.", "请检查网络后重试。", "接続を確認して再試行してください。"]),
    ("РЕЗУЛЬТАТЫ", ["RESULTS", "ERGEBNISSE", "RÉSULTATS", "结果", "結果"]),
    ("СБРОСИТЬ К ИСХОДНЫМ", ["RESET TO DEFAULTS", "AUF STANDARD ZURÜCKSETZEN", "RÉINITIALISER", "恢复默认", "初期値に戻す"]),
    ("СВОИ ШРИФТЫ", ["YOUR FONTS", "EIGENE SCHRIFTEN", "VOS POLICES", "自定义字体", "自分のフォント"]),
    ("СОХРАНИТЬ КАРТИНКУ", ["SAVE IMAGE", "BILD SPEICHERN", "ENREGISTRER L'IMAGE", "保存图片", "画像を保存"]),
    ("Своих шрифтов пока нет.", ["No custom fonts yet.", "Noch keine eigenen Schriften.", "Aucune police personnalisée.", "还没有自定义字体。", "カスタムフォントはまだありません。"]),
    ("ТРЕКОВ", ["TRACKS", "TITEL", "MORCEAUX", "曲目", "曲"]),
    ("УБРАТЬ", ["REMOVE", "ENTFERNEN", "RETIRER", "移除", "削除"]),
    ("Удалить из истории", ["Remove from history", "Aus dem Verlauf entfernen", "Retirer de l'historique", "从历史记录中移除", "履歴から削除"]),
    ("ФАЙЛЫ", ["FILES", "DATEIEN", "FICHIERS", "文件", "ファイル"]),
    ("ФАЙЛЫ И ОБЛОЖКИ", ["FILES AND COVERS", "DATEIEN UND COVER", "FICHIERS ET POCHETTES", "文件和封面", "ファイルとカバー"]),
    ("ЦИТАТЫ", ["QUOTES", "ZITATE", "CITATIONS", "引文", "引用"]),

    ("БИБЛИОТЕКИ", ["LIBRARIES", "BIBLIOTHEKEN", "BIBLIOTHÈQUES", "库", "ライブラリ"]),
    ("УВЕДОМЛЕНИЯ", ["NOTICES", "HINWEISE", "MENTIONS", "声明", "通知"]),
    ("Открытые лицензии и уведомления правообладателей. Нажмите на строку, чтобы прочитать текст.", ["Open licenses and copyright notices. Click a row to read the text.", "Offene Lizenzen und Rechteinhaber-Hinweise. Klicke auf eine Zeile, um den Text zu lesen.", "Licences ouvertes et mentions des ayants droit. Cliquez sur une ligne pour lire le texte.", "开源许可证与版权声明。点击某一行即可阅读全文。", "オープンライセンスと著作権表示。行をクリックすると全文を表示します。"]),

    ("Шрифты", ["Fonts", "Schriften", "Polices", "字体", "フォント"]),
    ("НЕ УДАЛОСЬ УСТАНОВИТЬ ШРИФТ", ["COULD NOT INSTALL THE FONT", "SCHRIFT KONNTE NICHT INSTALLIERT WERDEN", "IMPOSSIBLE D'INSTALLER LA POLICE", "无法安装字体", "フォントをインストールできません"]),
    ("ШРИФТ УСТАНОВЛЕН", ["FONT INSTALLED", "SCHRIFT INSTALLIERT", "POLICE INSTALLÉE", "字体已安装", "フォントをインストールしました"]),
    ("ШРИФТ УДАЛЁН", ["FONT REMOVED", "SCHRIFT ENTFERNT", "POLICE SUPPRIMÉE", "字体已删除", "フォントを削除しました"]),
    ("СБРОС", ["RESET", "ZURÜCKSETZEN", "RÉINITIALISER", "重置", "リセット"]),
    ("ШРИФТЫ СБРОШЕНЫ", ["FONTS RESET", "SCHRIFTEN ZURÜCKGESETZT", "POLICES RÉINITIALISÉES", "字体已重置", "フォントをリセットしました"]),
    ("ШРИФТЫ УЖЕ ПО УМОЛЧАНИЮ", ["FONTS ARE ALREADY DEFAULT", "SCHRIFTEN SIND BEREITS STANDARD", "POLICES DÉJÀ PAR DÉFAUT", "字体已是默认", "フォントは既に初期値です"]),
    ("Трек недоступен", ["Track unavailable", "Titel nicht verfügbar", "Morceau indisponible", "曲目不可用", "曲を再生できません"]),
    ("Не удалось открыть трек", ["Could not open the track", "Titel konnte nicht geöffnet werden", "Impossible d'ouvrir le morceau", "无法打开曲目", "曲を開けません"]),
    ("АЛЬБОМЫ УДАЛЕНЫ", ["ALBUMS DELETED", "ALBEN GELÖSCHT", "ALBUMS SUPPRIMÉS", "专辑已删除", "アルバムを削除しました"]),
    ("Аудио", ["Audio", "Audio", "Audio", "音频", "オーディオ"]),
    ("НЕПОДДЕРЖИВАЕМЫЙ ФОРМАТ", ["UNSUPPORTED FORMAT", "NICHT UNTERSTÜTZTES FORMAT", "FORMAT NON PRIS EN CHARGE", "不支持的格式", "未対応の形式"]),
    ("Аудиоустройство недоступно: {err}", ["Audio device unavailable: {err}", "Audiogerät nicht verfügbar: {err}", "Périphérique audio indisponible : {err}", "音频设备不可用：{err}", "オーディオデバイスを利用できません：{err}"]),
    ("Файл не найден: {err}", ["File not found: {err}", "Datei nicht gefunden: {err}", "Fichier introuvable : {err}", "找不到文件：{err}", "ファイルが見つかりません：{err}"]),
    ("Не удалось открыть трек: {err}", ["Could not open the track: {err}", "Titel konnte nicht geöffnet werden: {err}", "Impossible d'ouvrir le morceau : {err}", "无法打开曲目：{err}", "曲を開けません：{err}"]),
    ("Не удалось создать поток: {err}", ["Could not create the stream: {err}", "Stream konnte nicht erstellt werden: {err}", "Impossible de créer le flux : {err}", "无法创建音频流：{err}", "ストリームを作成できません：{err}"]),
    ("Файл не найден: {e}", ["File not found: {e}", "Datei nicht gefunden: {e}", "Fichier introuvable : {e}", "找不到文件：{e}", "ファイルが見つかりません：{e}"]),
    ("Не удалось открыть трек: {e}", ["Could not open the track: {e}", "Titel konnte nicht geöffnet werden: {e}", "Impossible d'ouvrir le morceau : {e}", "无法打开曲目：{e}", "曲を開けません：{e}"]),
    ("Не удалось открыть трек: нет аудиодорожки", ["Could not open the track: no audio stream", "Titel konnte nicht geöffnet werden: keine Audiospur", "Impossible d'ouvrir le morceau : aucune piste audio", "无法打开曲目：没有音频轨道", "曲を開けません：音声トラックがありません"]),
    ("Не удалось прочитать трек: {e}", ["Could not read the track: {e}", "Titel konnte nicht gelesen werden: {e}", "Impossible de lire le morceau : {e}", "无法读取曲目：{e}", "曲を読み込めません：{e}"]),
    ("Не удалось декодировать трек", ["Could not decode the track", "Titel konnte nicht dekodiert werden", "Impossible de décoder le morceau", "无法解码曲目", "曲をデコードできません"]),
    ("Не удалось декодировать трек: {e}", ["Could not decode the track: {e}", "Titel konnte nicht dekodiert werden: {e}", "Impossible de décoder le morceau : {e}", "无法解码曲目：{e}", "曲をデコードできません：{e}"]),
    ("ПЛОСКИЙ", ["FLAT", "FLACH", "PLAT", "平坦", "フラット"]),
    ("ВОКАЛ", ["VOCAL", "GESANG", "VOCAL", "人声", "ボーカル"]),
    ("РОК", ["ROCK", "ROCK", "ROCK", "摇滚", "ロック"]),
    ("СВОЙ", ["CUSTOM", "EIGEN", "PERSO", "自定义", "カスタム"]),
    ("ЗАТУХАНИЕ", ["DAMPING", "DÄMPFUNG", "AMORTISSEMENT", "衰减", "ダンピング"]),
    ("УРОВЕНЬ", ["LEVEL", "PEGEL", "NIVEAU", "电平", "レベル"]),
    ("СИЛА", ["STRENGTH", "STÄRKE", "INTENSITÉ", "强度", "強さ"]),
    ("ФОН", ["BACKGROUND", "HINTERGRUND", "FOND", "背景", "背景"]),
    ("ПОВЕРХНОСТЬ", ["SURFACE", "OBERFLÄCHE", "SURFACE", "表面", "サーフェス"]),
    ("ПОВЕРХНОСТЬ 2", ["SURFACE 2", "OBERFLÄCHE 2", "SURFACE 2", "表面 2", "サーフェス 2"]),
    ("ОСНОВНОЙ ТЕКСТ", ["MAIN TEXT", "HAUPTTEXT", "TEXTE PRINCIPAL", "主文本", "メインテキスト"]),
    ("СЕРЫЙ", ["GRAY", "GRAU", "GRIS", "灰色", "グレー"]),
    ("ТУСКЛЫЙ", ["DIM", "GEDÄMPFT", "ATTÉNUÉ", "暗淡", "淡色"]),
    ("ЛИНИИ", ["LINES", "LINIEN", "LIGNES", "线条", "ライン"]),
    ("АКЦЕНТ", ["ACCENT", "AKZENT", "ACCENT", "强调色", "アクセント"]),
    ("В файле не найдены темы", ["No themes found in the file", "Keine Designs in der Datei gefunden", "Aucun thème trouvé dans le fichier", "文件中没有找到主题", "ファイルにテーマが見つかりません"]),
    ("КАТАЛОГ НЕ ОТВЕЧАЕТ", ["CATALOG NOT RESPONDING", "KATALOG ANTWORTET NICHT", "CATALOGUE NE RÉPOND PAS", "目录无响应", "カタログが応答しません"]),
    ("Каталог вернул пустой ответ", ["The catalog returned an empty response", "Der Katalog gab eine leere Antwort zurück", "Le catalogue a renvoyé une réponse vide", "目录返回了空响应", "カタログが空の応答を返しました"]),
    ("Каталог вернул непонятный ответ", ["The catalog returned an unreadable response", "Der Katalog gab eine unlesbare Antwort zurück", "Le catalogue a renvoyé une réponse illisible", "目录返回了无法解析的响应", "カタログが解読できない応答を返しました"]),
    ("Ничего не найдено", ["Nothing found", "Nichts gefunden", "Aucun résultat", "没有找到", "見つかりません"]),
    ("Попробуйте другое название, исполнителя или альбом.", ["Try another title, artist or album.", "Versuche einen anderen Titel, Künstler oder ein anderes Album.", "Essayez un autre titre, artiste ou album.", "试试其他曲名、艺术家或专辑。", "別の曲名・アーティスト・アルバムでお試しください。"]),
    ("Поиск музыки", ["Search music", "Musik suchen", "Rechercher de la musique", "搜索音乐", "音楽を検索"]),
    ("Найдите трек по названию или исполнителю. Прослушанные онлайн-треки появятся в истории.", ["Find a track by title or artist. Tracks you play online appear in history.", "Finde einen Titel nach Name oder Künstler. Online gespielte Titel erscheinen im Verlauf.", "Trouvez un morceau par titre ou artiste. Les morceaux écoutés en ligne apparaissent dans l'historique.", "按曲名或艺术家查找曲目。在线播放的曲目会出现在历史记录中。", "曲名やアーティストで曲を探します。オンラインで再生した曲は履歴に表示されます。"]),
    ("ПЛЕЙЛИСТ ПУСТ", ["PLAYLIST IS EMPTY", "PLAYLIST IST LEER", "LA PLAYLIST EST VIDE", "播放列表为空", "プレイリストは空です"]),
    ("СКОПИРОВАНО", ["COPIED", "KOPIERT", "COPIÉ", "已复制", "コピーしました"]),
    ("Не удалось прочитать файл лицензии: {}", ["Could not read the license file: {}", "Lizenzdatei konnte nicht gelesen werden: {}", "Impossible de lire le fichier de licence : {}", "无法读取许可证文件：{}", "ライセンスファイルを読み込めません：{}"]),
    ("УДАЛИТЬ АЛЬБОМЫ", ["DELETE ALBUMS", "ALBEN LÖSCHEN", "SUPPRIMER LES ALBUMS", "删除专辑", "アルバムを削除"]),
    ("ТРЕКИ ОСТАНУТСЯ В БИБЛИОТЕКЕ, АЛЬБОМЫ НЕ ВОССТАНОВЯТСЯ ПРИ СКАНИРОВАНИИ", ["TRACKS STAY IN THE LIBRARY; ALBUMS WILL NOT RETURN AFTER A RESCAN", "TITEL BLEIBEN IN DER BIBLIOTHEK; ALBEN KOMMEN BEIM NEUEN SCAN NICHT ZURÜCK", "LES MORCEAUX RESTENT DANS LA BIBLIOTHÈQUE ; LES ALBUMS NE REVIENDRONT PAS APRÈS UNE NOUVELLE ANALYSE", "曲目会留在音乐库；重新扫描后专辑不会恢复", "曲はライブラリに残ります。再スキャンしてもアルバムは戻りません"]),
    ("ТРЕКИ ОСТАНУТСЯ В БИБЛИОТЕКЕ, АЛЬБОМ НЕ ВОССТАНОВИТСЯ ПРИ СКАНИРОВАНИИ", ["TRACKS STAY IN THE LIBRARY; THE ALBUM WILL NOT RETURN AFTER A RESCAN", "TITEL BLEIBEN IN DER BIBLIOTHEK; DAS ALBUM KOMMT BEIM NEUEN SCAN NICHT ZURÜCK", "LES MORCEAUX RESTENT DANS LA BIBLIOTHÈQUE ; L'ALBUM NE REVIENDRA PAS APRÈS UNE NOUVELLE ANALYSE", "曲目会留在音乐库；重新扫描后专辑不会恢复", "曲はライブラリに残ります。再スキャンしてもアルバムは戻りません"]),
    ("ДОБАВЛЕНО В ЦИТАТЫ", ["ADDED TO QUOTES", "ZU ZITATEN HINZUGEFÜGT", "AJOUTÉ AUX CITATIONS", "已添加到引文", "引用に追加しました"]),
    ("УБРАНО ИЗ ЦИТАТ", ["REMOVED FROM QUOTES", "AUS ZITATEN ENTFERNT", "RETIRÉ DES CITATIONS", "已从引文移除", "引用から削除しました"]),
    ("ДОБАВЛЕНО В ОЧЕРЕДЬ", ["ADDED TO QUEUE", "ZUR WARTESCHLANGE HINZUGEFÜGT", "AJOUTÉ À LA FILE", "已添加到队列", "キューに追加しました"]),
    ("Добавлено в очередь", ["Added to queue", "Zur Warteschlange hinzugefügt", "Ajouté à la file", "已添加到队列", "キューに追加しました"]),
    ("Удалено из истории", ["Removed from history", "Aus dem Verlauf entfernt", "Retiré de l'historique", "已从历史记录移除", "履歴から削除しました"]),
    ("Текст", ["Text", "Text", "Texte", "文本", "テキスト"]),
    ("ДОБАВЛЕНО ТРЕКОВ: {added}", ["TRACKS ADDED: {added}", "TITEL HINZUGEFÜGT: {added}", "MORCEAUX AJOUTÉS : {added}", "已添加曲目：{added}", "追加した曲：{added}"]),
    ("ПРОПУЩЕННЫХ ОБЛОЖЕК НЕТ", ["NO MISSING COVERS", "KEINE FEHLENDEN COVER", "AUCUNE POCHETTE MANQUANTE", "没有缺失的封面", "不足しているカバーはありません"]),
    ("ОБНОВЛЕНИЕ ВСЕХ ОБЛОЖЕК", ["UPDATING ALL COVERS", "ALLE COVER WERDEN AKTUALISIERT", "MISE À JOUR DE TOUTES LES POCHETTES", "正在更新全部封面", "すべてのカバーを更新中"]),
    ("НЕЧЕГО СБРАСЫВАТЬ", ["NOTHING TO RESET", "NICHTS ZURÜCKZUSETZEN", "RIEN À RÉINITIALISER", "没有可重置的内容", "リセットするものがありません"]),
    ("ОБЛОЖКИ СБРОШЕНЫ: {cleared}", ["COVERS RESET: {cleared}", "COVER ZURÜCKGESETZT: {cleared}", "POCHETTES RÉINITIALISÉES : {cleared}", "封面已重置：{cleared}", "カバーをリセット：{cleared}"]),
    ("ВЫ ДЕЙСТВИТЕЛЬНО ХОТИТЕ УДАЛИТЬ ТЕМУ?", ["DO YOU REALLY WANT TO DELETE THE THEME?", "MÖCHTEST DU DAS DESIGN WIRKLICH LÖSCHEN?", "VOULEZ-VOUS VRAIMENT SUPPRIMER LE THÈME ?", "确定要删除该主题吗？", "本当にテーマを削除しますか？"]),
    ("ИМПОРТ: ДОБАВЛЕНО {added}, ПРОПУЩЕНО {skipped}", ["IMPORT: {added} ADDED, {skipped} SKIPPED", "IMPORT: {added} HINZUGEFÜGT, {skipped} ÜBERSPRUNGEN", "IMPORT : {added} AJOUTÉS, {skipped} IGNORÉS", "导入：已添加 {added}，跳过 {skipped}", "インポート：{added} 件追加、{skipped} 件スキップ"]),
    ("{label}: {} / {total}, ОШИБОК: {failed}", ["{label}: {} / {total}, ERRORS: {failed}", "{label}: {} / {total}, FEHLER: {failed}", "{label} : {} / {total}, ERREURS : {failed}", "{label}：{} / {total}，错误：{failed}", "{label}：{} / {total}、エラー：{failed}"]),
    ("ОШИБОК: 0", ["ERRORS: 0", "FEHLER: 0", "ERREURS : 0", "错误：0", "エラー：0"]),
    ("УДАЛИТЬ АЛЬБОМЫ", ["DELETE ALBUMS", "ALBEN LÖSCHEN", "SUPPRIMER LES ALBUMS", "删除专辑", "アルバムを削除"]),

    ("ТРЕК ДОБАВЛЕН", ["TRACK ADDED", "TITEL HINZUGEFÜGT", "MORCEAU AJOUTÉ", "已添加曲目", "曲を追加しました"]),
    ("ТРЕК УЖЕ В БИБЛИОТЕКЕ", ["TRACK IS ALREADY IN THE LIBRARY", "TITEL IST BEREITS IN DER BIBLIOTHEK", "LE MORCEAU EST DÉJÀ DANS LA BIBLIOTHÈQUE", "曲目已在音乐库中", "曲はすでにライブラリにあります"]),



    ("АУДИОУСТРОЙСТВО ПЕРЕКЛЮЧЕНО", ["AUDIO DEVICE SWITCHED", "AUDIOGERÄT GEWECHSELT", "PÉRIPHÉRIQUE AUDIO CHANGÉ", "音频设备已切换", "オーディオデバイスを切り替えました"]),

];

static MAP: Lazy<HashMap<&'static str, &'static [&'static str; 5]>> = Lazy::new(|| {
    let mut map = HashMap::with_capacity(DICT.len() + EXTRA.len());
    for (key, value) in DICT {
        map.insert(*key, value);
    }
    for (key, value) in EXTRA {
        map.insert(*key, value);
    }
    map
});

pub fn tr<'a>(lang: Lang, key: &'a str) -> Cow<'a, str> {
    if lang == Lang::Ru {
        return Cow::Borrowed(key);
    }
    let Some(index) = lang.index() else {
        return Cow::Borrowed(key);
    };
    match MAP.get(key) {
        Some(values) => Cow::Borrowed(values[index]),
        None => Cow::Borrowed(key),
    }
}

pub fn upper(lang: Lang, key: &str) -> String {
    tr(lang, key).to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_language_is_english() {
        // Программа должна изначально запускаться на английском.
        assert_eq!(Lang::default(), Lang::En);
        assert_eq!(Lang::from_code(""), Lang::En);
        assert_eq!(Lang::from_code("unknown"), Lang::En);
        // Явные коды продолжают работать.
        assert_eq!(Lang::from_code("ru"), Lang::Ru);
        assert_eq!(Lang::from_code("en"), Lang::En);
    }

    #[test]
    fn english_translation_is_applied() {
        assert_eq!(tr(Lang::En, "ПОИСК"), "SEARCH");
        // Русский возвращает ключ как есть.
        assert_eq!(tr(Lang::Ru, "ПОИСК"), "ПОИСК");
    }
}
