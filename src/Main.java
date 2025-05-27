import java.util.InputMismatchException;
import java.util.Scanner;

public class Main {

    // Deklaration der Konstanten für minimale und maximale Eingaben
    private static final double MIN_WEIGHT_KG = 40.0;
    private static final double MAX_WEIGHT_KG = 500.0;
    private static final double MIN_HEIGHT_M = 1.0;
    private static final double MAX_HEIGHT_M = 3.0;

    public static void main(String[] args) {
        
        // Kurze Erläuterung des Programms und Hinweis auf Min. & Max. Werte
        System.out.println("BMI Berechner");
        System.out.println("Dieses Programm berechnet den BMI (Body Mass Index)");
        System.out.println("Geben sie ihr Gewicht in Kilogramm an. Minimum 40 kg & Maximum 500 kg");
        System.out.println("Geben sie ihr Höhe in Meter an. Minimum 1 m  & Maximum 3 m");
        System.out.println("-------------------");

        Scanner input = new Scanner(System.in);

        try {

            System.out.print("Gewicht in Kilogrammen eingeben: ");
            double weight = input.nextDouble();

            // Überprüfung der Eingaben auf Gültigkeit
            if (weight < MIN_WEIGHT_KG || weight > MAX_WEIGHT_KG) {
                System.out.printf("Fehler: Gewicht muss zwischen %.2f und %.2f kg liegen.\n", MIN_WEIGHT_KG, MAX_WEIGHT_KG);
                return;
            }

            System.out.print("Höhe in Centimeter eingeben: ");
            double height = input.nextDouble();

            // Überprüfung der Eingaben auf Gültigkeit
            if (height < MIN_HEIGHT_M || height > MAX_HEIGHT_M) {
                System.out.printf("Fehler: Höhe muss zwischen %.2f und %.2f cm liegen.\n", MIN_HEIGHT_M, MAX_HEIGHT_M);
                return;
            }

            // Berechnung des BMI
            double bmi = weight / (height * height);

            // Ausgabe des BMI und der Kategorie
            System.out.printf("Der BMI ist: %.2f\n", bmi);
            System.out.printf("Der BMI liegt in folgender Kategorie: %s\n", getCategory(bmi));

        } catch (InputMismatchException e) {
            // Hinweis auf Eingabe Fehler
            System.out.println("Fehler: Bitte geben sie nur Zahlen ein.");
        } catch (Exception e) {
            // Hinweis auf andere Fehler
            System.out.println("Fehler: " + e.getMessage());
        } finally {
            input.close();
        }

    }

    // Methode zur Festlegung der Kategorie
    public static String getCategory(double bmi) {
        if (bmi < 16) {
            return "Starkes Untergewicht";
        } else if (bmi <= 17) {
            return "Mäßiges Untergewicht";
        } else if (bmi < 18.5) {
            return "Leichtes Untergewicht";
        } else if (bmi < 25) {
            return "Normalgewicht";
        } else if (bmi < 30) {
            return "Präadipositas";
        } else if (bmi < 35) {
            return "Adipositas Grad I";
        } else if (bmi < 40) {
            return "Adipositas Grad II";
        } else {
            return "Adipositas Grad III";
        }
    }
}