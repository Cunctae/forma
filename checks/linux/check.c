/* Creates every Cunctum UI component with GTK 4, and checks how it behaves and looks.
   Build first: forma build --target linux --out dist/linux examples/cunctum */
#include "../../dist/linux/cunctum.h"

static int failures = 0;

static void check(const char *name, gboolean is_right)
{
    if (is_right) return;
    g_print("FAILED %s\n", name);
    failures++;
}

/* Compares the pixel at a relative position with a color from the CSS. */
static void check_color(cairo_surface_t *image, GtkWidget *root, const char *name, GtkWidget *widget, double x, double y, guint32 expected)
{
    graphene_rect_t box;
    if (!gtk_widget_compute_bounds(widget, root, &box)) {
        check(name, FALSE);
        return;
    }
    int px = (int)(box.origin.x + box.size.width * x), py = (int)(box.origin.y + box.size.height * y);
    guint32 *row = (guint32 *)(cairo_image_surface_get_data(image) + py * cairo_image_surface_get_stride(image));
    guint32 actual = row[px] & 0xffffff;
    if (actual != expected) g_print("%s: %06x is not %06x\n", name, actual, expected);
    check(name, actual == expected);
}

int main(int argc, char **argv)
{
    gtk_init();
    GtkWidget *window = gtk_window_new();
    GtkWidget *list = gtk_box_new(GTK_ORIENTATION_VERTICAL, 16);
    gtk_window_set_child(GTK_WINDOW(window), list);
    gtk_window_set_decorated(GTK_WINDOW(window), FALSE);
#define ADD(name, widget) GtkWidget *name = widget; gtk_box_append(GTK_BOX(list), name)
    ADD(buttons, gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8));
    GtkWidget *outlined = cunctum_button_new("Save", CUNCTUM_BUTTON_SIZE_SMALL, CUNCTUM_BUTTON_VARIANT_OUTLINED);
    GtkWidget *filled = cunctum_button_new("Save", CUNCTUM_BUTTON_SIZE_MEDIUM, CUNCTUM_BUTTON_VARIANT_FILLED);
    GtkWidget *disabled = cunctum_button_new("Disabled", CUNCTUM_BUTTON_SIZE_SMALL, CUNCTUM_BUTTON_VARIANT_FILLED);
    gtk_widget_set_sensitive(disabled, FALSE);
    GtkWidget *hovered = cunctum_button_new("Hovered", CUNCTUM_BUTTON_SIZE_SMALL, CUNCTUM_BUTTON_VARIANT_OUTLINED);
    gtk_widget_set_state_flags(hovered, GTK_STATE_FLAG_PRELIGHT, FALSE);
    GtkWidget *pressed = cunctum_button_new("Pressed", CUNCTUM_BUTTON_SIZE_SMALL, CUNCTUM_BUTTON_VARIANT_OUTLINED);
    gtk_widget_set_state_flags(pressed, GTK_STATE_FLAG_ACTIVE, FALSE);
    GtkWidget *all[] = {outlined, filled, disabled, hovered, pressed};
    for (guint i = 0; i < G_N_ELEMENTS(all); i++) {
        gtk_widget_set_valign(all[i], GTK_ALIGN_CENTER);
        gtk_box_append(GTK_BOX(buttons), all[i]);
    }
    ADD(input, cunctum_input_new("Email", "Email address"));
    ADD(checked, cunctum_checkbox_new("Checked"));
    gtk_check_button_set_active(GTK_CHECK_BUTTON(checked), TRUE);
    ADD(unchecked, cunctum_checkbox_new("Not checked"));
    ADD(slider, cunctum_slider_new("Volume", 0, 100, 1));
    gtk_range_set_value(GTK_RANGE(slider), 25);
    ADD(heading, cunctum_label_new("Heading", CUNCTUM_LABEL_KIND_H1));
    ADD(text, cunctum_label_new("Small text", CUNCTUM_LABEL_KIND_P12));
    ADD(icons, gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8));
    for (guint i = CUNCTUM_ICON_NAME_ARROW_LEFT; i <= CUNCTUM_ICON_NAME_X; i++)
        gtk_box_append(GTK_BOX(icons), cunctum_icon_new(i, "Icon"));
    ADD(card, cunctum_card_new());
    GtkWidget *avatar = cunctum_avatar_new(gtk_label_new("A"), "Ada", CUNCTUM_AVATAR_SIZE_MEDIUM);
    GtkWidget *title = cunctum_label_new("Title", CUNCTUM_LABEL_KIND_H2);
    gtk_box_append(GTK_BOX(card), avatar);
    gtk_box_append(GTK_BOX(card), title);
    gtk_box_append(GTK_BOX(card), cunctum_separator_new(GTK_ORIENTATION_VERTICAL));
    ADD(progress, cunctum_progress_new("Upload"));
    gtk_progress_bar_set_fraction(GTK_PROGRESS_BAR(progress), 0.5);
    ADD(separator, cunctum_separator_new(GTK_ORIENTATION_HORIZONTAL));

    check("heading role", gtk_accessible_get_accessible_role(GTK_ACCESSIBLE(heading)) == GTK_ACCESSIBLE_ROLE_HEADING);
    check("text role", gtk_accessible_get_accessible_role(GTK_ACCESSIBLE(text)) != GTK_ACCESSIBLE_ROLE_HEADING);
    check("unknown value uses the default", gtk_widget_has_css_class(cunctum_label_new("", 99), "kind--p16"));
    check("heading level", !gtk_test_accessible_check_property(GTK_ACCESSIBLE(heading), GTK_ACCESSIBLE_PROPERTY_LEVEL, 1));
    check("input label", !gtk_test_accessible_check_property(GTK_ACCESSIBLE(input), GTK_ACCESSIBLE_PROPERTY_LABEL, "Email"));
    check("avatar label", !gtk_test_accessible_check_property(GTK_ACCESSIBLE(avatar), GTK_ACCESSIBLE_PROPERTY_LABEL, "Ada"));
    check("input", GTK_IS_ENTRY(input) && GTK_IS_CHECK_BUTTON(unchecked));

    gtk_window_present(GTK_WINDOW(window));
    gint64 end = g_get_monotonic_time() + G_USEC_PER_SEC;
    while (g_get_monotonic_time() < end) g_main_context_iteration(NULL, FALSE);

    GtkWidget *icon = gtk_widget_get_first_child(icons);
    check("icon size", gtk_widget_get_width(icon) == CUNCTUM_SIZE_ICON && gtk_widget_get_height(icon) == CUNCTUM_SIZE_ICON);
    graphene_rect_t left, right;
    check("card gap", gtk_widget_compute_bounds(avatar, card, &left) && gtk_widget_compute_bounds(title, card, &right) &&
                          right.origin.x - left.origin.x - left.size.width == CUNCTUM_SPACE_16);

    /* Draws the window into an image with a white background. */
    int width = gtk_widget_get_width(window), height = gtk_widget_get_height(window);
    GdkPaintable *paintable = gtk_widget_paintable_new(window);
    GtkSnapshot *snapshot = gtk_snapshot_new();
    gdk_paintable_snapshot(paintable, snapshot, width, height);
    GskRenderNode *node = gtk_snapshot_free_to_node(snapshot);
    cairo_surface_t *image = cairo_image_surface_create(CAIRO_FORMAT_RGB24, width, height);
    cairo_t *cr = cairo_create(image);
    cairo_set_source_rgb(cr, 1, 1, 1);
    cairo_paint(cr);
    gsk_render_node_draw(node, cr);
    cairo_surface_flush(image);
    if (argc > 1) cairo_surface_write_to_png(image, argv[1]);

    check_color(image, window, "filled button", filled, 0.15, 0.5, 0x943e0d);
    check_color(image, window, "outlined button", outlined, 0.15, 0.5, 0xffffff);
    check_color(image, window, "disabled button", disabled, 0.12, 0.5, 0xfafafa);
    check_color(image, window, "shadow of the hovered button", hovered, 0.5, 1.05, 0x000000);
    check_color(image, window, "pressed button", pressed, 0.12, 0.5, 0xf5e7e6);
    check_color(image, window, "avatar", avatar, 0.5, 0.1, 0x64b5f6);
    check_color(image, window, "progress done", progress, 0.25, 0.5, 0xa80a00);
    check_color(image, window, "progress left", progress, 0.75, 0.5, 0xffebee);
    check_color(image, window, "separator", separator, 0.5, 0.5, 0xa80a00);
    g_print(failures ? "%d Linux checks failed\n" : "all Linux checks passed\n", failures);
    return failures != 0;
}
