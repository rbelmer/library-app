import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import library_app

ApplicationWindow {
    width: 640
    height: 400
    visible: true
    title: "Hello Qt Bridge"

    RowLayout {
        anchors.fill: parent
        spacing: 0

        // Liste d'onglets à gauche
        ListView {
            id: tabs
            Layout.preferredWidth: 160
            Layout.fillHeight: true
            clip: true
            focus: true
            model: ["Manage Members", "Manage Books", "Manage authors"]

            delegate: ItemDelegate {
                required property string modelData
                required property int index

                width: ListView.view.width
                text: modelData
                highlighted: ListView.isCurrentItem
                onClicked: tabs.currentIndex = index
            }
        }

        // Séparateur
        Rectangle {
            Layout.preferredWidth: 1
            Layout.fillHeight: true
            color: palette.mid
        }

        // Contenu : les pages suivent l'ordre du model
        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: tabs.currentIndex

        }
    }
}
