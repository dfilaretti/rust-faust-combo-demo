import("stdfaust.lib");

speed = hslider("Speed [unit:Hz]", 5, 0.1, 20, 0.01);
amount = hslider("Amount", 0.5, 0, 1, 0.01);
lfo = os.osc(speed) : *(0.5) : +(0.5);

tremolo = _ * (1 - amount + amount * lfo);

process = tremolo;